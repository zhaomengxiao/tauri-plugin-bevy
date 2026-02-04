//! Camera management API - shared between desktop and mobile.

use crate::{bevy, models, Result};

/// Set a camera preset for a viewport.
///
/// This registers a camera configuration for the viewport.
/// The camera will be updated on the next frame by the sync_camera_config system.
pub fn set_camera_preset(
    runtime: &mut bevy::BevyRuntime,
    viewport_id: &str,
    preset: models::CameraPreset,
) -> Result<()> {
    let config = preset.to_config();
    let world = runtime.app_mut().world_mut();

    // Register in config registry - the sync_camera_config system will update the camera
    let mut config_registry = world.resource_mut::<bevy::CameraConfigRegistry>();
    config_registry.register(viewport_id.to_string(), config);

    eprintln!("[BEVY INFO] Camera preset '{:?}' registered for viewport '{}'", preset, viewport_id);

    Ok(())
}

/// Set a camera transform for a viewport.
///
/// This directly sets the transform for a camera.
/// The camera will be updated on the next frame by the sync_camera_config system.
pub fn set_camera_transform(
    runtime: &mut bevy::BevyRuntime,
    viewport_id: &str,
    transform: models::CameraTransform,
) -> Result<()> {
    let position = transform.position_vec3();
    let look_at = transform.look_at_vec3();
    let up = transform.up_vec3();

    let world = runtime.app_mut().world_mut();

    // Register in config registry - the sync_camera_config system will update the camera
    let config = bevy::DefaultCameraConfig {
        position,
        look_at,
        up,
        order: 0,
    };
    let mut config_registry = world.resource_mut::<bevy::CameraConfigRegistry>();
    config_registry.register(viewport_id.to_string(), config);

    eprintln!("[BEVY INFO] Camera transform registered for viewport '{}'", viewport_id);

    Ok(())
}

/// Get the current transform for a viewport's camera.
///
/// Returns the registered config or None if not found.
pub fn get_camera_transform(
    runtime: &bevy::BevyRuntime,
    viewport_id: &str,
) -> Result<Option<models::CameraTransform>> {
    let world = runtime.app().world();
    let config_registry = world.resource::<bevy::CameraConfigRegistry>();

    Ok(config_registry.get(viewport_id).map(|config| models::CameraTransform {
        position: config.position.to_array(),
        look_at: config.look_at.to_array(),
        up: config.up.to_array(),
    }))
}
