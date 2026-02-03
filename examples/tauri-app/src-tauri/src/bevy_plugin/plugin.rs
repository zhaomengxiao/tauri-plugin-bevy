//! Bevy Plugin for the demo scene.
//!
//! This module implements a standard Bevy Plugin that can be registered
//! with the Bevy app during initialization.

use bevy::prelude::*;
use crate::bevy_plugin::demo_scene::{setup_interactive_scene, rotate_shapes, draw_mesh_intersections};
use crate::bevy_plugin::keyboard_camera::KeyboardCameraPlugin;

/// Demo scene plugin implementing standard Bevy Plugin trait.
///
/// This plugin registers all systems and resources needed for the
/// interactive demo scene with 3D shapes, lighting, and mouse picking.
pub struct DemoScenePlugin;

impl Plugin for DemoScenePlugin {
    fn build(&self, app: &mut App) {
        // Register the keyboard camera plugin for WASD movement
        app.add_plugins(KeyboardCameraPlugin);

        // Register startup system to create the scene
        app.add_systems(Startup, setup_interactive_scene);

        // Register update systems for animation and interactions
        app.add_systems(Update, rotate_shapes);
        app.add_systems(Update, draw_mesh_intersections);
    }

    fn name(&self) -> &str {
        "DemoScenePlugin"
    }
}
