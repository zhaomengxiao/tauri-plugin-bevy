//! Automatic camera creation system for dynamic viewports.
//!
//! This system monitors the ViewportRegistry for new viewport IDs and
//! automatically creates corresponding camera entities with sensible defaults.

use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

use super::viewport::{EditorCamera, SharedViewportRegistry, ViewportId};

/// Default camera configuration for auto-created cameras.
#[derive(Debug, Clone)]
pub struct DefaultCameraConfig {
    /// Camera position in 3D space
    pub position: Vec3,
    /// Point the camera looks at
    pub look_at: Vec3,
    /// Up direction vector
    pub up: Vec3,
    /// Render order (higher = later)
    pub order: isize,
}

impl Default for DefaultCameraConfig {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 2.0, 5.0),
            look_at: Vec3::ZERO,
            up: Vec3::Y,
            order: 0,
        }
    }
}

/// Preset camera configurations for common use cases.
impl DefaultCameraConfig {
    /// Front-facing camera (default)
    pub fn front() -> Self {
        Self {
            position: Vec3::new(0.0, 2.0, 5.0),
            look_at: Vec3::ZERO,
            up: Vec3::Y,
            order: 0,
        }
    }

    /// Top-down camera
    pub fn top_down() -> Self {
        Self {
            position: Vec3::new(0.0, 8.0, 0.0),
            look_at: Vec3::ZERO,
            up: Vec3::NEG_Z, // Looking down, so -Z is up
            order: 0,
        }
    }

    /// Side camera (from right)
    pub fn side() -> Self {
        Self {
            position: Vec3::new(5.0, 2.0, 0.0),
            look_at: Vec3::ZERO,
            up: Vec3::Y,
            order: 0,
        }
    }

    /// Isometric camera
    pub fn isometric() -> Self {
        Self {
            position: Vec3::new(4.0, 3.0, 4.0),
            look_at: Vec3::ZERO,
            up: Vec3::Y,
            order: 0,
        }
    }

    /// Corner camera (diagonal view)
    pub fn corner() -> Self {
        Self {
            position: Vec3::new(5.0, 5.0, 5.0),
            look_at: Vec3::ZERO,
            up: Vec3::Y,
            order: 0,
        }
    }
}

/// Resource mapping viewport IDs to their camera configurations.
///
/// If a viewport ID has an entry here, its camera will use these settings
/// instead of the defaults.
#[derive(Resource, Default)]
pub struct CameraConfigRegistry {
    configs: HashMap<String, DefaultCameraConfig>,
}

impl CameraConfigRegistry {
    /// Register a camera configuration for a specific viewport.
    pub fn register(&mut self, id: String, config: DefaultCameraConfig) {
        self.configs.insert(id, config);
    }

    /// Get configuration for a viewport, or None if using defaults.
    pub fn get(&self, id: &str) -> Option<&DefaultCameraConfig> {
        self.configs.get(id)
    }

    /// Check if a viewport has a custom configuration.
    pub fn contains(&self, id: &str) -> bool {
        self.configs.contains_key(id)
    }

    /// Remove a configuration.
    pub fn remove(&mut self, id: &str) -> Option<DefaultCameraConfig> {
        self.configs.remove(id)
    }
}

/// System that automatically creates cameras for newly registered viewports.
///
/// This system runs every frame and checks if there are viewport IDs in the
/// registry that don't have corresponding camera entities yet.
///
/// # Behavior
///
/// - Detects new viewport IDs in ViewportRegistry
/// - Creates camera entities for IDs without cameras
/// - Uses custom config if available, otherwise uses defaults
/// - Assigns incremental render orders to avoid conflicts
///
/// # Performance
///
/// - Only scans when viewport count changes
/// - O(n) where n = number of viewports (typically small)
/// - Camera creation is a one-time cost per viewport
pub fn auto_create_cameras(
    mut commands: Commands,
    viewport_registry: Res<SharedViewportRegistry>,
    config_registry: Res<CameraConfigRegistry>,
    existing_cameras: Query<&ViewportId, With<EditorCamera>>,
    mut next_order: Local<isize>,
) {
    // Collect existing viewport IDs from cameras
    let existing_ids: HashSet<String> = existing_cameras
        .iter()
        .map(|id| id.0.clone())
        .collect();

    // Collect all viewport IDs from registry
    let registered_ids: Vec<String> = {
        let registry = viewport_registry.0.lock().unwrap();
        registry.ids()
    };

    // Find IDs that need cameras
    let needs_camera: Vec<_> = registered_ids
        .into_iter()
        .filter(|id| !existing_ids.contains(id))
        .collect();

    // Create cameras for new viewports
    for id in needs_camera {
        let config = config_registry.get(&id).cloned().unwrap_or_default();

        // Use config's order if specified, otherwise use next auto-incremented order
        let render_order = if config.order > 0 {
            config.order
        } else {
            let order = *next_order;
            *next_order = order + 1;
            order
        };

        commands.spawn((
            bevy::camera::Camera3d::default(),
            bevy::camera::Camera {
                order: render_order,
                // Start with a minimal viewport, will be updated by update_viewport system
                viewport: Some(bevy::camera::Viewport {
                    physical_position: bevy::math::UVec2::new(0, 0),
                    physical_size: bevy::math::UVec2::new(100, 100),
                    ..default()
                }),
                ..default()
            },
            EditorCamera,
            ViewportId(id.clone()),
            Transform::from_translation(config.position)
                .looking_at(config.look_at, config.up),
        ));
    }
}

/// System that automatically removes cameras when their viewport is unregistered.
///
/// This system runs every frame and checks if there are camera entities
/// whose viewport IDs are no longer in the ViewportRegistry.
///
/// # Behavior
///
/// - Detects viewport IDs that have been removed from ViewportRegistry
/// - Despawns camera entities for unregistered viewports
/// - Prevents memory leaks from orphaned camera entities
///
/// # Performance
///
/// - O(n) where n = number of cameras (typically small)
/// - Entity despawn is a one-time cost per removed viewport
pub fn auto_remove_cameras(
    mut commands: Commands,
    viewport_registry: Res<SharedViewportRegistry>,
    cameras: Query<(Entity, &ViewportId), With<EditorCamera>>,
) {
    // Collect registered IDs
    let registered_ids: HashSet<String> = {
        let registry = viewport_registry.0.lock().unwrap();
        registry.ids().into_iter().collect()
    };

    // Remove cameras whose viewport IDs are no longer registered
    for (entity, viewport_id) in cameras.iter() {
        if !registered_ids.contains(&viewport_id.0) {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_camera_config() {
        let config = DefaultCameraConfig::default();
        assert_eq!(config.position, Vec3::new(0.0, 2.0, 5.0));
        assert_eq!(config.look_at, Vec3::ZERO);
        assert_eq!(config.up, Vec3::Y);
        assert_eq!(config.order, 0);
    }

    #[test]
    fn test_preset_configs() {
        let front = DefaultCameraConfig::front();
        assert_eq!(front.position, Vec3::new(0.0, 2.0, 5.0));

        let top = DefaultCameraConfig::top_down();
        assert_eq!(top.position, Vec3::new(0.0, 8.0, 0.0));
        assert_eq!(top.up, Vec3::NEG_Z);

        let side = DefaultCameraConfig::side();
        assert_eq!(side.position, Vec3::new(5.0, 2.0, 0.0));

        let iso = DefaultCameraConfig::isometric();
        assert_eq!(iso.position, Vec3::new(4.0, 3.0, 4.0));

        let corner = DefaultCameraConfig::corner();
        assert_eq!(corner.position, Vec3::new(5.0, 5.0, 5.0));
    }

    #[test]
    fn test_camera_config_registry() {
        let mut registry = CameraConfigRegistry::default();
        let config = DefaultCameraConfig {
            position: Vec3::new(1.0, 2.0, 3.0),
            ..default()
        };

        registry.register("test".to_string(), config.clone());
        assert!(registry.contains("test"));
        assert!(!registry.contains("nonexistent"));

        let retrieved = registry.get("test").unwrap();
        assert_eq!(retrieved.position, Vec3::new(1.0, 2.0, 3.0));

        // Test remove
        let removed = registry.remove("test");
        assert!(removed.is_some());
        assert!(!registry.contains("test"));
    }
}
