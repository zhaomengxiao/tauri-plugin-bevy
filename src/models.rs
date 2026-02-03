//! Request and response models for the Bevy plugin.

use serde::{Deserialize, Serialize};

// === Viewport Models ===

/// Configuration for a camera viewport.
///
/// Uses normalized coordinates (0-1) relative to the window.
/// Supports clipping information for proper viewport truncation when DOM elements
/// are partially outside the window bounds.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewportConfig {
    /// Unique identifier for this viewport.
    pub id: String,
    /// X position of the visible area in normalized coordinates (0-1).
    pub x: f32,
    /// Y position of the visible area in normalized coordinates (0-1).
    pub y: f32,
    /// Width of the visible area in normalized coordinates (0-1).
    pub width: f32,
    /// Height of the visible area in normalized coordinates (0-1).
    pub height: f32,
    /// Original width of the element before clipping (normalized 0-1).
    /// If not provided, defaults to `width` (no clipping).
    #[serde(default)]
    pub original_width: Option<f32>,
    /// Original height of the element before clipping (normalized 0-1).
    /// If not provided, defaults to `height` (no clipping).
    #[serde(default)]
    pub original_height: Option<f32>,
    /// Horizontal clip offset - how much of the left side is clipped (normalized 0-1 relative to original size).
    /// 0 means no left clipping, 0.5 means the left half is clipped.
    #[serde(default)]
    pub clip_offset_x: Option<f32>,
    /// Vertical clip offset - how much of the top side is clipped (normalized 0-1 relative to original size).
    /// 0 means no top clipping, 0.5 means the top half is clipped.
    #[serde(default)]
    pub clip_offset_y: Option<f32>,
}

impl ViewportConfig {
    /// Create a new viewport config (without clipping).
    pub fn new(id: String, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id,
            x,
            y,
            width,
            height,
            original_width: None,
            original_height: None,
            clip_offset_x: None,
            clip_offset_y: None,
        }
    }

    /// Create a new viewport config with clipping information.
    pub fn with_clipping(
        id: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        original_width: f32,
        original_height: f32,
        clip_offset_x: f32,
        clip_offset_y: f32,
    ) -> Self {
        Self {
            id,
            x,
            y,
            width,
            height,
            original_width: Some(original_width),
            original_height: Some(original_height),
            clip_offset_x: Some(clip_offset_x),
            clip_offset_y: Some(clip_offset_y),
        }
    }

    /// Get the original width (or visible width if not clipped).
    pub fn get_original_width(&self) -> f32 {
        self.original_width.unwrap_or(self.width)
    }

    /// Get the original height (or visible height if not clipped).
    pub fn get_original_height(&self) -> f32 {
        self.original_height.unwrap_or(self.height)
    }

    /// Get the horizontal clip offset (0 if not clipped).
    pub fn get_clip_offset_x(&self) -> f32 {
        self.clip_offset_x.unwrap_or(0.0)
    }

    /// Get the vertical clip offset (0 if not clipped).
    pub fn get_clip_offset_y(&self) -> f32 {
        self.clip_offset_y.unwrap_or(0.0)
    }

    /// Check if this viewport is clipped.
    pub fn is_clipped(&self) -> bool {
        self.original_width.is_some() || self.original_height.is_some()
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
    /// Optional viewport ID for viewport-specific keyboard input.
    #[serde(default)]
    pub viewport_id: Option<String>,
}

impl KeyboardInput {
    /// Create a new keyboard input.
    pub fn new(key: String, pressed: bool) -> Self {
        Self {
            key,
            pressed,
            viewport_id: None,
        }
    }

    /// Create a new keyboard input with viewport ID.
    pub fn with_viewport(key: String, pressed: bool, viewport_id: String) -> Self {
        Self {
            key,
            pressed,
            viewport_id: Some(viewport_id),
        }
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
    /// The type of mouse event.
    #[serde(default)]
    pub event_type: String,
}

impl MouseInput {
    /// Create a new mouse input.
    pub fn new(
        viewport_id: Option<String>,
        x: f32,
        y: f32,
        button: Option<String>,
        pressed: bool,
        event_type: &str,
    ) -> Self {
        Self {
            viewport_id,
            x,
            y,
            button,
            pressed,
            event_type: event_type.to_string(),
        }
    }

    /// Create a mouse move event.
    pub fn move_event(viewport_id: Option<String>, x: f32, y: f32) -> Self {
        Self {
            viewport_id,
            x,
            y,
            button: None,
            pressed: false,
            event_type: "move".to_string(),
        }
    }

    /// Create a mouse button event.
    pub fn button_event(viewport_id: Option<String>, x: f32, y: f32, button: &str, pressed: bool) -> Self {
        Self {
            viewport_id,
            x,
            y,
            button: Some(button.to_string()),
            pressed,
            event_type: "button".to_string(),
        }
    }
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

// === Runtime State Models ===

/// State information about the Bevy runtime.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeState {
    /// Whether the runtime is initialized and ready.
    pub ready: bool,
    /// Whether the runtime exists (may exist but not ready).
    pub exists: bool,
    /// Current frame count.
    pub frame_count: u64,
    /// Number of registered viewports.
    pub viewport_count: usize,
}

impl RuntimeState {
    /// Create a new runtime state.
    pub fn new(
        ready: bool,
        exists: bool,
        frame_count: u64,
        viewport_count: usize,
    ) -> Self {
        Self {
            ready,
            exists,
            frame_count,
            viewport_count,
        }
    }

    /// Create a not-ready state.
    pub fn not_ready() -> Self {
        Self {
            ready: false,
            exists: false,
            frame_count: 0,
            viewport_count: 0,
        }
    }
}

// === Camera Models ===

/// Camera transform for setting camera position and orientation.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraTransform {
    /// Camera position in 3D space.
    pub position: [f32; 3],
    /// Point the camera looks at.
    pub look_at: [f32; 3],
    /// Up direction vector.
    #[serde(default = "default_up")]
    pub up: [f32; 3],
}

fn default_up() -> [f32; 3] {
    [0.0, 1.0, 0.0]
}

impl Default for CameraTransform {
    fn default() -> Self {
        Self {
            position: [0.0, 2.0, 5.0],
            look_at: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
        }
    }
}

impl CameraTransform {
    /// Create a new camera transform.
    pub fn new(position: [f32; 3], look_at: [f32; 3]) -> Self {
        Self {
            position,
            look_at,
            up: [0.0, 1.0, 0.0],
        }
    }

    /// Create a new camera transform with custom up vector.
    pub fn with_up(position: [f32; 3], look_at: [f32; 3], up: [f32; 3]) -> Self {
        Self {
            position,
            look_at,
            up,
        }
    }

    /// Convert to Bevy Vec3 for position.
    pub fn position_vec3(&self) -> bevy::math::Vec3 {
        bevy::math::Vec3::from(self.position)
    }

    /// Convert to Bevy Vec3 for look_at.
    pub fn look_at_vec3(&self) -> bevy::math::Vec3 {
        bevy::math::Vec3::from(self.look_at)
    }

    /// Convert to Bevy Vec3 for up.
    pub fn up_vec3(&self) -> bevy::math::Vec3 {
        bevy::math::Vec3::from(self.up)
    }
}

/// Camera preset names for common configurations.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraPreset {
    /// Front-facing camera.
    Front,
    /// Top-down camera.
    TopDown,
    /// Side camera (from right).
    Side,
    /// Isometric camera.
    Isometric,
    /// Corner camera (diagonal view).
    Corner,
}

impl CameraPreset {
    /// Get the DefaultCameraConfig for this preset.
    pub fn to_config(&self) -> crate::auto_camera::DefaultCameraConfig {
        match self {
            CameraPreset::Front => crate::auto_camera::DefaultCameraConfig::front(),
            CameraPreset::TopDown => crate::auto_camera::DefaultCameraConfig::top_down(),
            CameraPreset::Side => crate::auto_camera::DefaultCameraConfig::side(),
            CameraPreset::Isometric => crate::auto_camera::DefaultCameraConfig::isometric(),
            CameraPreset::Corner => crate::auto_camera::DefaultCameraConfig::corner(),
        }
    }

    /// Convert to CameraTransform.
    pub fn to_transform(&self) -> CameraTransform {
        let config = self.to_config();
        CameraTransform {
            position: config.position.to_array(),
            look_at: config.look_at.to_array(),
            up: config.up.to_array(),
        }
    }
}

impl From<&crate::auto_camera::DefaultCameraConfig> for CameraTransform {
    fn from(config: &crate::auto_camera::DefaultCameraConfig) -> Self {
        Self {
            position: config.position.to_array(),
            look_at: config.look_at.to_array(),
            up: config.up.to_array(),
        }
    }
}

/// Request to set a camera preset for a viewport.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetCameraPresetRequest {
    /// Viewport ID.
    pub viewport_id: String,
    /// Camera preset to use.
    pub preset: CameraPreset,
}

/// Request to set a camera transform for a viewport.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetCameraTransformRequest {
    /// Viewport ID.
    pub viewport_id: String,
    /// Camera transform.
    pub transform: CameraTransform,
}

/// Request to get camera transform for a viewport.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCameraTransformRequest {
    /// Viewport ID.
    pub viewport_id: String,
}

/// Response with camera transform.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraTransformResponse {
    /// Viewport ID.
    pub viewport_id: String,
    /// Camera transform.
    pub transform: Option<CameraTransform>,
}

// === Viewport Focus Models ===

/// Request to set keyboard focus to a specific viewport.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(non_snake_case)]
pub struct SetViewportFocusRequest {
    /// Viewport ID to receive keyboard focus.
    pub viewportId: String,
}

// === Scene Query Models ===

/// Request to list all entities in the scene.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListEntitiesRequest {
    /// Filter to only entities with specific components.
    /// Supported: "all", "cameras", "named"
    #[serde(default = "default_entity_filter")]
    pub filter: String,
}

fn default_entity_filter() -> String {
    "named".to_string()
}

/// Response with list of entities.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListEntitiesResponse {
    /// List of entities with their IDs and names.
    pub entities: Vec<EntityInfo>,
}

/// Basic entity information for responses.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityInfo {
    /// Entity ID.
    pub id: String,
    /// Entity name if present.
    pub name: Option<String>,
}
