//! Viewport management API - shared between desktop and mobile.

use crate::bevy::SharedViewportRegistry;
use crate::Result;

/// Trait for viewport management operations.
#[allow(dead_code)]
pub trait ViewportAPI {
    /// Set viewport configuration (without clipping - for backward compatibility).
    fn set_viewport(&self, id: String, x: f32, y: f32, width: f32, height: f32) -> Result<()>;

    /// Set viewport configuration with clipping information.
    fn set_viewport_with_clipping(
        &self,
        id: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        original_width: f32,
        original_height: f32,
        clip_offset_x: f32,
        clip_offset_y: f32,
    ) -> Result<()>;

    /// Get the number of registered viewports.
    fn viewport_count(&self) -> usize;

    /// List all viewport IDs.
    fn list_viewports(&self) -> Vec<String>;

    /// Remove a viewport by ID.
    fn remove_viewport(&self, id: &str) -> bool;
}

/// Set viewport configuration (without clipping - for backward compatibility).
pub fn set_viewport(
    registry: &SharedViewportRegistry,
    id: String,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> Result<()> {
    registry.set_viewport(&id, x, y, width, height);
    Ok(())
}

/// Set viewport configuration with clipping information.
#[allow(clippy::too_many_arguments)]
pub fn set_viewport_with_clipping(
    registry: &SharedViewportRegistry,
    id: String,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    original_width: f32,
    original_height: f32,
    clip_offset_x: f32,
    clip_offset_y: f32,
) -> Result<()> {
    registry.set_viewport_with_clipping(
        &id,
        x,
        y,
        width,
        height,
        original_width,
        original_height,
        clip_offset_x,
        clip_offset_y,
    );
    Ok(())
}
