//! Request and response models for the Bevy plugin.

use serde::{Deserialize, Serialize};

// === Viewport Models ===

/// Configuration for a camera viewport.
///
/// Uses normalized coordinates (0-1) relative to the window.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewportConfig {
    /// Unique identifier for this viewport.
    pub id: String,
    /// X position in normalized coordinates (0-1).
    pub x: f32,
    /// Y position in normalized coordinates (0-1).
    pub y: f32,
    /// Width in normalized coordinates (0-1).
    pub width: f32,
    /// Height in normalized coordinates (0-1).
    pub height: f32,
}

impl ViewportConfig {
    /// Create a new viewport config.
    pub fn new(id: String, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id,
            x,
            y,
            width,
            height,
        }
    }

    /// Check if this config differs significantly from another.
    /// Used to avoid unnecessary updates when values haven't changed much.
    pub fn differs_significantly(&self, other: &ViewportConfig, threshold: f32) -> bool {
        (self.x - other.x).abs() > threshold
            || (self.y - other.y).abs() > threshold
            || (self.width - other.width).abs() > threshold
            || (self.height - other.height).abs() > threshold
    }
}

/// Multiple viewport configurations for batch updates.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchViewportConfig {
    /// Array of viewport configurations.
    pub viewports: Vec<ViewportConfig>,
}

impl BatchViewportConfig {
    /// Create a new batch config from a vector of viewport configs.
    pub fn new(viewports: Vec<ViewportConfig>) -> Self {
        Self { viewports }
    }
}

/// Information about a viewport.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewportInfo {
    /// Unique identifier for this viewport.
    pub id: String,
    /// X position in normalized coordinates (0-1).
    pub x: f32,
    /// Y position in normalized coordinates (0-1).
    pub y: f32,
    /// Width in normalized coordinates (0-1).
    pub width: f32,
    /// Height in normalized coordinates (0-1).
    pub height: f32,
}

// === Input Models ===

/// Keyboard input event.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardInput {
    /// Key code (e.g., "KeyW", "Space", "Enter").
    pub key: String,
    /// Whether the key is pressed (true) or released (false).
    pub pressed: bool,
}

impl KeyboardInput {
    /// Create a new keyboard input.
    pub fn new(key: String, pressed: bool) -> Self {
        Self { key, pressed }
    }
}

/// Mouse input event.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MouseInput {
    /// Optional viewport ID for the mouse event.
    pub viewport_id: Option<String>,
    /// X position in normalized coordinates (0-1).
    pub x: f32,
    /// Y position in normalized coordinates (0-1).
    pub y: f32,
    /// Optional button identifier (e.g., "Left", "Right", "Middle").
    pub button: Option<String>,
    /// Whether the button is pressed (true) or released (false).
    pub pressed: bool,
}

// === Bevy Options ===

/// Configuration options for the Bevy plugin.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BevyOptions {
    /// Target frame rate (default: 60).
    pub target_fps: Option<u32>,
    /// Whether the window should be transparent (default: true).
    pub transparent: Option<bool>,
    /// Whether to enable the Bevy UI plugin (default: false).
    pub enable_ui: Option<bool>,
    /// Whether to enable the Bevy audio plugin (default: false).
    pub enable_audio: Option<bool>,
    /// Whether to enable the Bevy animation plugin (default: false).
    pub enable_animation: Option<bool>,
    /// Whether to enable the Bevy GLTF plugin (default: false).
    pub enable_gltf: Option<bool>,
}

impl Default for BevyOptions {
    fn default() -> Self {
        Self {
            target_fps: Some(60),
            transparent: Some(true),
            enable_ui: Some(false),
            enable_audio: Some(false),
            enable_animation: Some(false),
            enable_gltf: Some(false),
        }
    }
}

// === Legacy (for compatibility) ===

/// Legacy ping request (kept for compatibility).
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PingRequest {
    pub value: Option<String>,
}

/// Legacy ping response (kept for compatibility).
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PingResponse {
    pub value: Option<String>,
}
