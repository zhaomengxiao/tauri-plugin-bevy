//! Scene query API - shared between desktop and mobile.

use crate::{bevy, models, Result};

/// List entities in the scene.
///
/// @param filter - Filter type: "named" (entities with Name), "cameras", or "all" (with names)
pub fn list_entities(runtime: &mut bevy::BevyRuntime, filter: &str) -> Result<Vec<models::EntityInfo>> {
    let world = runtime.app_mut().world_mut();

    let scene_entities = match filter {
        "cameras" => bevy::list_cameras(world),
        _ => bevy::list_named_entities(world),
    };

    // Convert scene::EntityInfo to models::EntityInfo
    let entities = scene_entities
        .into_iter()
        .map(|e| models::EntityInfo {
            id: e.id,
            name: e.name,
        })
        .collect();

    Ok(entities)
}
