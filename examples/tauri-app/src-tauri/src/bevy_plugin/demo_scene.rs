//! Interactive demo scene with mesh picking support.
//!
//! This module provides a 3D scene with interactive objects that respond to mouse input.

use bevy::color::palettes::tailwind::*;
use bevy::prelude::*;
use bevy::ecs::observer::On;
use bevy::picking::pointer::PointerInteraction;
use bevy::picking::events::{Pointer, Over, Out, Press, Release, Drag};
use std::f32::consts::PI;

/// Marker component for our interactive shapes.
#[derive(Component)]
pub struct InteractiveShape;

/// Marker component for rotating objects.
#[derive(Component)]
pub struct AutoRotates;

/// Stores material handles for interactive shapes
#[derive(Resource, Clone)]
pub struct InteractiveMaterials {
    pub white: Handle<StandardMaterial>,
    pub hover: Handle<StandardMaterial>,
    pub pressed: Handle<StandardMaterial>,
}

pub const SHAPES_X_EXTENT: f32 = 10.0;
const Z_EXTENT: f32 = 3.0;

/// Setup an interactive 3D scene with mesh picking.
///
/// This scene includes:
/// - Multiple interactive 3D shapes (cubes, spheres, cylinders, etc.)
/// - Hover effects (color changes)
/// - Drag-to-rotate functionality
/// - Visual indicators for mouse position
pub fn setup_interactive_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Set up the materials with nice colors
    let white_matl = materials.add(Color::WHITE);
    let ground_matl = materials.add(Color::srgb(0.15, 0.1, 0.05));
    let hover_matl = materials.add(Color::srgb(0.3, 0.8, 1.0)); // Cyan
    let pressed_matl = materials.add(Color::srgb(1.0, 0.9, 0.3)); // Yellow

    // Store materials as a resource for observer access
    commands.insert_resource(InteractiveMaterials {
        white: white_matl.clone(),
        hover: hover_matl.clone(),
        pressed: pressed_matl.clone(),
    });

    // Create various shapes - using simpler shapes for Bevy 0.18 compatibility
    let shapes: Vec<(&str, Handle<Mesh>)> = vec![
        ("Cube", meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        ("Sphere", meshes.add(Sphere::new(0.5).mesh().ico(5).unwrap())),
        ("Cylinder", meshes.add(Cylinder::new(0.5, 1.0))),
        ("Capsule", meshes.add(Capsule3d::new(0.4, 1.0))),
        ("Torus", meshes.add(Torus::new(0.4, 0.15))),
    ];

    let num_shapes = shapes.len();

    // Spawn the shapes in a row
    for (i, (name, mesh)) in shapes.into_iter().enumerate() {
        let x = -SHAPES_X_EXTENT / 2.0 + (i as f32 / (num_shapes - 1) as f32) * SHAPES_X_EXTENT;

        let _entity = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(white_matl.clone()),
                Transform::from_xyz(x, 1.0, Z_EXTENT / 2.0)
                    .with_rotation(Quat::from_rotation_x(-PI / 6.)),
                InteractiveShape,
                AutoRotates,
                Name::new(format!("Shape_{}", name)),
            ))
            // Bevy 0.18 observers use On<Pointer<E>> as the event parameter
            .observe(|event: On<Pointer<Over>>,
                  mut materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
                  mats: Res<InteractiveMaterials>| {
                if let Ok(mut mat) = materials.get_mut(event.entity) {
                    mat.0 = mats.hover.clone();
                }
            })
            .observe(|event: On<Pointer<Out>>,
                  mut materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
                  mats: Res<InteractiveMaterials>| {
                if let Ok(mut mat) = materials.get_mut(event.entity) {
                    mat.0 = mats.white.clone();
                }
            })
            .observe(|event: On<Pointer<Press>>,
                  mut materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
                  mats: Res<InteractiveMaterials>| {
                if let Ok(mut mat) = materials.get_mut(event.entity) {
                    mat.0 = mats.pressed.clone();
                }
            })
            .observe(|event: On<Pointer<Release>>,
                  mut materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
                  mats: Res<InteractiveMaterials>| {
                if let Ok(mut mat) = materials.get_mut(event.entity) {
                    mat.0 = mats.hover.clone();
                }
            })
            .observe(|drag: On<Pointer<Drag>>,
                  mut transforms: Query<&mut Transform>| {
                if let Ok(mut transform) = transforms.get_mut(drag.entity) {
                    // Drag event directly contains delta field
                    transform.rotate_y(drag.delta.x * 0.02);
                    transform.rotate_x(drag.delta.y * 0.02);
                }
            })
            .id();
    }

    // Ground plane
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(30.0, 20.0))),
        MeshMaterial3d(ground_matl.clone()),
        Transform::from_xyz(0.0, 0.0, 0.0),
        bevy::picking::Pickable::IGNORE, // Disable picking for ground
    ));

    // Ambient light
    commands.spawn(AmbientLight {
        color: Color::srgb(1.0, 1.0, 1.0),
        brightness: 1500.0,
        affects_lightmapped_meshes: false,
    });

    // Directional light
    commands.spawn((
        DirectionalLight {
            illuminance: 8000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(5.0, 10.0, 5.0).looking_at(Vec3::ZERO, Vec3::NEG_Y),
    ));

    // Point light for better illumination
    commands.spawn((
        PointLight {
            intensity: 500_000.0,
            range: 30.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 8.0, 5.0),
    ));
}

/// Auto-rotate all shapes with the AutoRotates component.
pub fn rotate_shapes(time: Res<Time>, mut query: Query<&mut Transform, With<AutoRotates>>) {
    let dt = time.delta_secs();
    for mut transform in &mut query {
        transform.rotate_y(dt * 0.5);
    }
}

/// System to draw visual indicators for mouse intersections.
pub fn draw_mesh_intersections(
    pointers: Query<&PointerInteraction>,
    mut gizmos: Gizmos,
) {
    for interaction in pointers.iter() {
        if let Some((_entity, hit)) = interaction.get_nearest_hit() {
            if let Some(point) = hit.position {
                // Draw a small sphere at the hit point
                gizmos.sphere(point, 0.05, RED_500);

                // Draw an arrow showing the normal if available
                if let Some(normal) = hit.normal {
                    gizmos.arrow(point, point + normal.normalize() * 0.5, PINK_100);
                }
            }
        }
    }
}
