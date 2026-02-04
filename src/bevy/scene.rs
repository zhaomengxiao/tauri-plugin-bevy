//! Scene query API for frontend access to Bevy entities and components.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Basic entity information for frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityInfo {
    /// Entity ID (as a stable string identifier)
    pub id: String,
    /// Entity name if present
    pub name: Option<String>,
}

/// Serializable component data.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
#[allow(dead_code)]
pub enum ComponentData {
    /// Transform component (position, rotation, scale)
    Transform {
        #[serde(rename = "position")]
        pos: [f32; 3],
        #[serde(rename = "rotation")]
        rot: [f32; 4],
        #[serde(rename = "scale")]
        scale: [f32; 3],
    },
    /// Name component
    Name { value: String },
    /// Mesh component (has a 3D mesh)
    Mesh,
    /// Camera component
    Camera,
}

/// Resource for storing scene query cache.
#[derive(Resource, Default)]
pub struct SceneQueryCache {
    /// Cached entity list (updated on request)
    pub entities: Vec<EntityInfo>,
    /// Last frame count when cache was updated
    pub last_frame: u64,
}

/// Plugin that registers scene query resources.
pub struct SceneQueryPlugin;

impl Plugin for SceneQueryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SceneQueryCache>();
    }
}

/// List entities with names from the world.
pub fn list_named_entities(world: &mut World) -> Vec<EntityInfo> {
    let mut entities = Vec::new();

    // Use a system to collect entities with names
    let mut query = world.query_filtered::<(Entity, Option<&Name>), ()>();

    for (entity, name) in query.iter(world) {
        let entity_id = entity.index().to_string();
        let info = EntityInfo {
            id: entity_id,
            name: name.map(|n| n.to_string()),
        };
        entities.push(info);
    }

    entities
}

/// List all cameras in the scene.
pub fn list_cameras(world: &mut World) -> Vec<EntityInfo> {
    let mut cameras = Vec::new();

    let mut query = world.query::<(Entity, &Camera)>();

    for (entity, _camera) in query.iter(world) {
        let entity_id = entity.index().to_string();
        cameras.push(EntityInfo {
            id: entity_id,
            name: None,
        });
    }

    cameras
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_info_serialization() {
        let info = EntityInfo {
            id: "123".to_string(),
            name: Some("TestEntity".to_string()),
        };

        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("123"));
        assert!(json.contains("TestEntity"));
    }
}
