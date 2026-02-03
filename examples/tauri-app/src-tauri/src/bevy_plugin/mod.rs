//! Bevy plugin module for the demo scene.
//!
//! This module contains the demo scene implementation as a Bevy plugin
//! that can be registered during app initialization.

pub mod demo_scene;
pub mod plugin;
pub mod keyboard_camera;

// Re-export the plugin and key types
pub use plugin::DemoScenePlugin;
// Re-export keyboard camera types for external use (API completeness)
#[allow(unused_imports)]
pub use keyboard_camera::{KeyboardCameraPlugin, KeyboardControlled, spawn_keyboard_controlled_camera};
