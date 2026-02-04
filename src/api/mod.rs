//! Shared API layer - common business logic for desktop and mobile.

mod camera;
mod scene;
mod ticker;
mod viewport;

pub use camera::{set_camera_preset, set_camera_transform, get_camera_transform};
pub use scene::list_entities;
pub use ticker::BevyFrameTicker;
pub use viewport::{ViewportAPI, set_viewport, set_viewport_with_clipping};
