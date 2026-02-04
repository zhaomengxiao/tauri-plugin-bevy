//! Bevy engine layer - all code that directly operates on Bevy ECS.

mod auto_camera;
mod runtime;
mod scene;
mod viewport;
mod viewport_input;
mod window;

pub use auto_camera::{
    CameraConfigRegistry, DefaultCameraConfig, auto_create_cameras, auto_remove_cameras,
};
pub use runtime::BevyRuntime;
pub use scene::{EntityInfo, SceneQueryCache, SceneQueryPlugin, list_cameras, list_named_entities};
pub use viewport::{
    EditorCamera, SharedViewportRegistry, ViewportClipData, ViewportClipRegistry,
    ViewportData, ViewportId, ViewportRegistry, update_viewport,
};
pub use viewport_input::{
    ViewportInputPlugin, ViewportInputState, ViewportMouseEvent, ViewportKeyboardEvent,
    ViewportMouseButton, MouseEventType, viewport_to_world_ray, point_in_viewport,
    window_to_viewport_coords,
};
pub use window::{
    replace_window_handle, handle_window_resize, handle_window_factor_change,
    css_to_physical_pixels, physical_to_css_pixels,
};
