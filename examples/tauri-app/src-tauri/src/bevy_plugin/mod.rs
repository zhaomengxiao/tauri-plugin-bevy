//! Bevy plugin module for the demo scene.
//!
//! This module contains the demo scene implementation as a Bevy plugin
//! that can be registered during app initialization.

pub mod demo_scene;
pub mod plugin;

// Re-export the plugin and key types
pub use plugin::DemoScenePlugin;
