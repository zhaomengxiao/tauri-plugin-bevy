//! Core Bevy runtime integration with Tauri event loop.

use bevy::app::PluginsState;
use bevy::camera::Viewport;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::render::RenderPlugin;
use bevy::tasks::tick_global_task_pools_on_main_thread;
use bevy::window::CompositeAlphaMode;
use std::sync::Arc;
use tauri::Runtime;

use crate::viewport::{EditorCamera, SharedViewportRegistry, ViewportId};
use tauri::WebviewWindow;

/// Bevy runtime that manages the Bevy App and provides external frame control.
///
/// # Safety
///
/// This type is marked `Send + Sync` to allow storage in Tauri's state management,
/// but the actual Bevy `App` is not thread-safe. All access to the runtime should
/// occur on the main thread only.
pub struct BevyRuntime {
    app: App,
    frame_count: u64,
}

// SAFETY: Bevy's App is not actually thread-safe, but we ensure all access
// occurs on the main thread through Tauri's event loop.
unsafe impl Send for BevyRuntime {}
unsafe impl Sync for BevyRuntime {}

impl BevyRuntime {
    /// Create a new Bevy runtime with a default scene.
    pub fn new<R: Runtime>(
        window: WebviewWindow<R>,
        viewport_registry: Arc<std::sync::Mutex<crate::viewport::ViewportRegistry>>,
    ) -> Self {
        let mut app = App::new();

        // Set up window
        app.insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.15)));
        app.insert_resource(SharedViewportRegistry(viewport_registry));

        // Insert the Tauri window as a NonSend resource (important!)
        app.insert_non_send_resource(window);

        // Configure Bevy plugins with primary window
        // The window handle will be replaced with Tauri's window in insert_window_handle
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Bevy".to_string(),
                        transparent: true,
                        composite_alpha_mode: CompositeAlphaMode::Auto,
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(WgpuSettings::default()),
                    ..default()
                })
                .disable::<bevy::ui::UiPlugin>()
                .disable::<bevy::audio::AudioPlugin>()
                .disable::<bevy::animation::AnimationPlugin>()
                .disable::<bevy::gltf::GltfPlugin>(),
        );

        // Add systems - replace window handle with Tauri window, then setup scene
        app.add_systems(
            Startup,
            (crate::window::replace_window_handle, setup_default_scene),
        );
        app.add_systems(Update, (rotate_cube, crate::viewport::update_viewport));

        app.finish();
        app.cleanup();

        Self {
            app,
            frame_count: 0,
        }
    }

    /// Update without internal sleep - for use when caller controls frame rate.
    pub fn update_without_sleep(&mut self) {
        self.frame_count += 1;

        if self.app.plugins_state() != PluginsState::Cleaned {
            if self.app.plugins_state() != PluginsState::Ready {
                tick_global_task_pools_on_main_thread();
            }
        }

        // Use catch_unwind to handle potential panics in app.update()
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.app.update();
        }));

        if let Err(e) = result {
            eprintln!(
                "[BEVY ERROR] update_without_sleep: app.update() panicked at frame={}: {:?}",
                self.frame_count, e
            );
        }
    }

    /// Handle a window event from Tauri.
    pub fn handle_window_event(&mut self, event: tauri::WindowEvent) {
        match event {
            tauri::WindowEvent::Resized(size) => {
                crate::window::handle_window_resize(size, &mut self.app)
            }
            tauri::WindowEvent::ScaleFactorChanged {
                scale_factor,
                new_inner_size,
                ..
            } => crate::window::handle_window_factor_change(
                scale_factor,
                new_inner_size,
                &mut self.app,
            ),
            _ => {}
        }
    }

    /// Inject keyboard input into Bevy from the frontend.
    pub fn inject_keyboard_input(&mut self, key: &str, pressed: bool) {
        let key_code = match key {
            "KeyW" | "w" | "W" => Some(KeyCode::KeyW),
            "KeyA" | "a" | "A" => Some(KeyCode::KeyA),
            "KeyS" | "s" | "S" => Some(KeyCode::KeyS),
            "KeyD" | "d" | "D" => Some(KeyCode::KeyD),
            "Space" | " " => Some(KeyCode::Space),
            "Enter" => Some(KeyCode::Enter),
            "Escape" | "Esc" => Some(KeyCode::Escape),
            _ => None,
        };

        if let Some(key_code) = key_code {
            let world = self.app.world_mut();
            let mut button_input = world.resource_mut::<ButtonInput<KeyCode>>();
            if pressed {
                button_input.press(key_code);
            } else {
                button_input.release(key_code);
            }
        }
    }

    /// Get the current frame count.
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Get mutable reference to the Bevy App.
    pub fn app_mut(&mut self) -> &mut App {
        &mut self.app
    }

    /// Get reference to the Bevy App.
    pub fn app(&self) -> &App {
        &self.app
    }
}

/// Setup a default 3D scene with two cameras (main and PIP).
fn setup_default_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    window: Single<&Window>,
) {
    let window_size = window.resolution.physical_size();

    // Main camera
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 0,
            viewport: Some(Viewport {
                physical_position: UVec2::new(window_size.x / 4, window_size.y / 4),
                physical_size: UVec2::new(window_size.x / 2, window_size.y / 2),
                ..default()
            }),
            ..default()
        },
        EditorCamera,
        ViewportId("main".to_string()),
        Transform::from_xyz(0.0, 2.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Picture-in-Picture camera
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 1,
            viewport: Some(Viewport {
                physical_position: UVec2::new(window_size.x - 200, 0),
                physical_size: UVec2::new(200, 150),
                ..default()
            }),
            ..default()
        },
        EditorCamera,
        ViewportId("pip".to_string()),
        Transform::from_xyz(5.0, 5.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Sidebar camera (top-down view)
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 2,
            viewport: Some(Viewport {
                physical_position: UVec2::new(window_size.x - 220, 160),
                physical_size: UVec2::new(200, 150),
                ..default()
            }),
            ..default()
        },
        EditorCamera,
        ViewportId("sidebar".to_string()),
        Transform::from_xyz(0.0, 8.0, 0.0).looking_at(Vec3::ZERO, Vec3::NEG_Y),
    ));

    // Bottom camera (isometric view)
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 3,
            viewport: Some(Viewport {
                physical_position: UVec2::new(0, window_size.y - 160),
                physical_size: UVec2::new(window_size.x, 150),
                ..default()
            }),
            ..default()
        },
        EditorCamera,
        ViewportId("bottom".to_string()),
        Transform::from_xyz(4.0, 3.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Lights
    commands.spawn(AmbientLight {
        color: Color::srgb(1.0, 1.0, 1.0),
        brightness: 1500.0,
        affects_lightmapped_meshes: false,
    });

    commands.spawn((
        DirectionalLight {
            illuminance: 8000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(5.0, 10.0, 5.0).looking_at(Vec3::ZERO, Vec3::NEG_Y),
    ));

    // Rotating cube
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.7, 0.9))),
        Transform::from_xyz(0.0, 0.5, 0.0),
        Rotates,
    ));

    // Background plane
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(30.0, 20.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.1, 0.6, 0.3))),
        Transform::from_xyz(0.0, 2.0, -2.0),
    ));

    // Floor
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(50.0, 50.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.15, 0.1, 0.05))),
        Transform::from_xyz(0.0, -1.0, 0.0),
    ));
}

#[derive(Component)]
struct Rotates;

fn rotate_cube(time: Res<Time>, mut query: Query<&mut Transform, With<Rotates>>) {
    for mut transform in query.iter_mut() {
        transform.rotate_y(time.delta_secs());
        transform.rotate_x(time.delta_secs() * 0.6);
    }
}
