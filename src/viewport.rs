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
#[derive(Debug, Clone, Default)]
pub struct ViewportData {
    /// X position in normalized coordinates (0-1).
    pub x: f32,
    /// Y position in normalized coordinates (0-1).
    pub y: f32,
    /// Width in normalized coordinates (0-1).
    pub width: f32,
    /// Height in normalized coordinates (0-1).
    pub height: f32,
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

    /// Set viewport data.
    pub fn set_viewport(&self, id: &str, x: f32, y: f32, width: f32, height: f32) {
        let mut registry = self.0.lock().unwrap();
        let viewport_data = registry.ensure(id);
        let mut data = viewport_data.lock().unwrap();
        data.x = x;
        data.y = y;
        data.width = width;
        data.height = height;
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

/// Update camera viewports from shared registry data.
///
/// This system runs every frame and updates camera viewports based on the
/// normalized coordinates stored in the shared registry.
pub fn update_viewport(
    viewport_registry: Res<SharedViewportRegistry>,
    window: Single<&Window>,
    mut cameras: Query<(&mut Camera, &ViewportId), With<EditorCamera>>,
) {
    let window_size = window.resolution.physical_size();

    // Collect all viewport data in one lock acquisition to reduce contention
    let viewport_data_list: Vec<(String, (f32, f32, f32, f32))> = {
        let registry = viewport_registry.0.lock().unwrap();
        cameras
            .iter()
            .filter_map(|(_, viewport_id)| {
                registry.get(&viewport_id.0).and_then(|data| {
                    let d = data.lock().unwrap();
                    // Include all viewports, even zero-sized ones (we'll handle them below)
                    Some((viewport_id.0.clone(), (d.x, d.y, d.width, d.height)))
                })
            })
            .collect()
    };

    // Update cameras outside the lock
    for (mut camera, viewport_id) in cameras.iter_mut() {
        if let Some((_, (x, y, width, height))) = viewport_data_list
            .iter()
            .find(|(id, _)| id == &viewport_id.0)
        {
            // Check if viewport has valid dimensions
            if *width <= 0.0 || *height <= 0.0 {
                // Deactivate the camera instead of setting viewport to None
                // (None would cause it to render to the entire window)
                camera.is_active = false;
                continue;
            }

            // Clamp viewport to window bounds to prevent Scissor Rect errors
            let x_clamped = x.clamp(0.0, 1.0);
            let y_clamped = y.clamp(0.0, 1.0);
            let width_clamped = width.clamp(0.0, 1.0 - x_clamped);
            let height_clamped = height.clamp(0.0, 1.0 - y_clamped);

            // Skip if viewport is too small or invalid after clamping
            if width_clamped <= 0.0 || height_clamped <= 0.0 {
                camera.is_active = false;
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

            camera.viewport = Some(Viewport {
                physical_position: safe_position,
                physical_size: safe_size,
                ..default()
            });
            camera.is_active = true;
        } else {
            // Viewport data not found - deactivate the camera
            camera.is_active = false;
        }
    }
}
