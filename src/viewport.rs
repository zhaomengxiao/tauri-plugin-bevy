//! Multi-viewport support for rendering Bevy content to multiple DOM elements.

use bevy::camera::Viewport;
use bevy::prelude::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Component to identify which viewport a camera belongs to.
#[derive(Component, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ViewportId(pub String);

/// Marker component for cameras that should receive viewport updates.
#[derive(Component)]
pub struct EditorCamera;

/// Thread-safe viewport data shared between Tauri and Bevy.
///
/// Uses normalized coordinates (0-1) relative to the window.
/// Supports clipping information for proper viewport truncation.
#[derive(Debug, Clone, Default)]
pub struct ViewportData {
    /// X position of the visible area in normalized coordinates (0-1).
    pub x: f32,
    /// Y position of the visible area in normalized coordinates (0-1).
    pub y: f32,
    /// Width of the visible area in normalized coordinates (0-1).
    pub width: f32,
    /// Height of the visible area in normalized coordinates (0-1).
    pub height: f32,
    /// Original width of the element before clipping (normalized 0-1).
    pub original_width: f32,
    /// Original height of the element before clipping (normalized 0-1).
    pub original_height: f32,
    /// Horizontal clip offset - portion of left side clipped (0-1 relative to original).
    pub clip_offset_x: f32,
    /// Vertical clip offset - portion of top side clipped (0-1 relative to original).
    pub clip_offset_y: f32,
}

/// Registry for multiple viewport data, keyed by ID.
#[derive(Resource, Default)]
pub struct ViewportRegistry {
    pub viewports: HashMap<String, Arc<Mutex<ViewportData>>>,
}

impl ViewportRegistry {
    /// Get viewport data by ID.
    pub fn get(&self, id: &str) -> Option<&Arc<Mutex<ViewportData>>> {
        self.viewports.get(id)
    }

    /// Ensure a viewport exists, creating it if necessary.
    pub fn ensure(&mut self, id: &str) -> Arc<Mutex<ViewportData>> {
        if !self.viewports.contains_key(id) {
            self.viewports.insert(
                id.to_string(),
                Arc::new(Mutex::new(ViewportData::default())),
            );
        }
        self.viewports.get(id).unwrap().clone()
    }

    /// Remove a viewport by ID.
    pub fn remove(&mut self, id: &str) -> Option<Arc<Mutex<ViewportData>>> {
        self.viewports.remove(id)
    }

    /// Get all viewport IDs.
    pub fn ids(&self) -> Vec<String> {
        self.viewports.keys().cloned().collect()
    }

    /// Get the number of viewports.
    pub fn len(&self) -> usize {
        self.viewports.len()
    }

    /// Check if the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.viewports.is_empty()
    }
}

/// Wrapper to share ViewportRegistry between Tauri and Bevy.
#[derive(Resource, Clone)]
pub struct SharedViewportRegistry(pub Arc<Mutex<ViewportRegistry>>);

impl Default for SharedViewportRegistry {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(ViewportRegistry::default())))
    }
}

impl SharedViewportRegistry {
    /// Create a new shared registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set viewport data (without clipping info - for backward compatibility).
    pub fn set_viewport(&self, id: &str, x: f32, y: f32, width: f32, height: f32) {
        self.set_viewport_with_clipping(id, x, y, width, height, width, height, 0.0, 0.0);
    }

    /// Set viewport data with clipping information.
    ///
    /// # Arguments
    /// * `id` - Viewport identifier
    /// * `x`, `y` - Position of visible area (normalized 0-1)
    /// * `width`, `height` - Size of visible area (normalized 0-1)
    /// * `original_width`, `original_height` - Original element size before clipping
    /// * `clip_offset_x`, `clip_offset_y` - How much is clipped from left/top (0-1 relative to original)
    #[allow(clippy::too_many_arguments)]
    pub fn set_viewport_with_clipping(
        &self,
        id: &str,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        original_width: f32,
        original_height: f32,
        clip_offset_x: f32,
        clip_offset_y: f32,
    ) {
        let mut registry = self.0.lock().unwrap();
        let viewport_data = registry.ensure(id);
        let mut data = viewport_data.lock().unwrap();
        data.x = x;
        data.y = y;
        data.width = width;
        data.height = height;
        data.original_width = original_width;
        data.original_height = original_height;
        data.clip_offset_x = clip_offset_x;
        data.clip_offset_y = clip_offset_y;
    }

    /// Get viewport count.
    pub fn count(&self) -> usize {
        let registry = self.0.lock().unwrap();
        registry.len()
    }

    /// List all viewport IDs.
    pub fn list_ids(&self) -> Vec<String> {
        let registry = self.0.lock().unwrap();
        registry.ids()
    }

    /// Remove a viewport.
    pub fn remove(&self, id: &str) -> bool {
        let mut registry = self.0.lock().unwrap();
        registry.remove(id).is_some()
    }
}

/// Viewport clipping data for camera projection adjustment.
#[derive(Debug, Clone, Default)]
pub struct ViewportClipData {
    /// Visible area position (normalized 0-1).
    pub x: f32,
    pub y: f32,
    /// Visible area size (normalized 0-1).
    pub width: f32,
    pub height: f32,
    /// Original element size before clipping (normalized 0-1).
    pub original_width: f32,
    pub original_height: f32,
    /// Clip offset (0-1 relative to original size).
    pub clip_offset_x: f32,
    pub clip_offset_y: f32,
}

impl ViewportClipData {
    /// Check if this viewport is clipped (partial visibility).
    pub fn is_clipped(&self) -> bool {
        let eps = 0.001;
        (self.original_width - self.width).abs() > eps
            || (self.original_height - self.height).abs() > eps
            || self.clip_offset_x.abs() > eps
            || self.clip_offset_y.abs() > eps
    }
}

/// Resource to store viewport clipping data for camera projection adjustment.
#[derive(Resource, Default)]
pub struct ViewportClipRegistry {
    pub clips: HashMap<String, ViewportClipData>,
}

/// Update camera viewports from shared registry data.
///
/// This system runs every frame and updates camera viewports based on the
/// normalized coordinates stored in the shared registry.
/// When a viewport is clipped (DOM element partially outside window), the viewport
/// is set to the visible area size, and the camera's sub_viewport is used to
/// render only the visible portion of the original scene.
pub fn update_viewport(
    viewport_registry: Res<SharedViewportRegistry>,
    window: Single<&Window>,
    mut cameras: Query<(&mut Camera, &ViewportId), With<EditorCamera>>,
    mut clip_registry: ResMut<ViewportClipRegistry>,
) {
    let window_size = window.resolution.physical_size();

    // Collect all viewport data in one lock acquisition to reduce contention
    let viewport_data_list: Vec<(String, ViewportClipData)> = {
        let registry = viewport_registry.0.lock().unwrap();
        cameras
            .iter()
            .filter_map(|(_, viewport_id)| {
                registry.get(&viewport_id.0).and_then(|data| {
                    let d = data.lock().unwrap();
                    Some((
                        viewport_id.0.clone(),
                        ViewportClipData {
                            x: d.x,
                            y: d.y,
                            width: d.width,
                            height: d.height,
                            original_width: d.original_width,
                            original_height: d.original_height,
                            clip_offset_x: d.clip_offset_x,
                            clip_offset_y: d.clip_offset_y,
                        },
                    ))
                })
            })
            .collect()
    };

    // Update cameras outside the lock
    for (mut camera, viewport_id) in cameras.iter_mut() {
        if let Some((_, clip_data)) = viewport_data_list
            .iter()
            .find(|(id, _)| id == &viewport_id.0)
        {
            // Check if viewport has valid dimensions
            if clip_data.width <= 0.0 || clip_data.height <= 0.0 {
                camera.is_active = false;
                clip_registry.clips.remove(&viewport_id.0);
                continue;
            }

            // Clamp viewport to window bounds to prevent Scissor Rect errors
            let x_clamped = clip_data.x.clamp(0.0, 1.0);
            let y_clamped = clip_data.y.clamp(0.0, 1.0);
            let width_clamped = clip_data.width.clamp(0.0, 1.0 - x_clamped);
            let height_clamped = clip_data.height.clamp(0.0, 1.0 - y_clamped);

            // Skip if viewport is too small or invalid after clamping
            if width_clamped <= 0.0 || height_clamped <= 0.0 {
                camera.is_active = false;
                clip_registry.clips.remove(&viewport_id.0);
                continue;
            }

            let physical_position = bevy::math::UVec2::new(
                (x_clamped * window_size.x as f32) as u32,
                (y_clamped * window_size.y as f32) as u32,
            );
            let physical_size = bevy::math::UVec2::new(
                ((width_clamped * window_size.x as f32) as u32).max(1),
                ((height_clamped * window_size.y as f32) as u32).max(1),
            );

            // Final safety check: ensure position + size doesn't exceed window
            let safe_position = bevy::math::UVec2::new(
                physical_position.x.min(window_size.x.saturating_sub(1)),
                physical_position.y.min(window_size.y.saturating_sub(1)),
            );
            let safe_size = bevy::math::UVec2::new(
                physical_size
                    .x
                    .min(window_size.x.saturating_sub(safe_position.x)),
                physical_size
                    .y
                    .min(window_size.y.saturating_sub(safe_position.y)),
            );

            // Set viewport to the visible area
            camera.viewport = Some(Viewport {
                physical_position: safe_position,
                physical_size: safe_size,
                ..default()
            });

            // Calculate and set sub_viewport for clipping
            // sub_viewport defines which portion of the camera's view to render
            // It uses normalized coordinates (0-1) where (0,0) is top-left
            if clip_data.is_clipped()
                && clip_data.original_width > 0.0
                && clip_data.original_height > 0.0
            {
                // Calculate the visible portion relative to the original element size
                // clip_offset is already in normalized coordinates relative to original size
                let sub_x = clip_data.clip_offset_x;
                let sub_y = clip_data.clip_offset_y;

                camera.sub_camera_view = Some(bevy::camera::SubCameraView {
                    // Full render size is the original element size in pixels
                    full_size: bevy::math::UVec2::new(
                        ((clip_data.original_width * window_size.x as f32) as u32).max(1),
                        ((clip_data.original_height * window_size.y as f32) as u32).max(1),
                    ),
                    // Offset is where in the full render we start (top-left of visible area)
                    offset: bevy::math::Vec2::new(
                        sub_x * clip_data.original_width * window_size.x as f32,
                        sub_y * clip_data.original_height * window_size.y as f32,
                    ),
                    // Size is the visible area size
                    size: bevy::math::UVec2::new(safe_size.x, safe_size.y),
                });

                // Store clip data for other systems that might need it
                clip_registry
                    .clips
                    .insert(viewport_id.0.clone(), clip_data.clone());
            } else {
                // No clipping - clear sub_camera_view
                camera.sub_camera_view = None;
                clip_registry.clips.remove(&viewport_id.0);
            }

            camera.is_active = true;
        } else {
            // Viewport data not found - deactivate the camera
            camera.is_active = false;
            clip_registry.clips.remove(&viewport_id.0);
        }
    }
}
