//! Unit tests for viewport registry functionality.

use tauri_plugin_bevy::{SharedViewportRegistry, ViewportData};

#[test]
fn test_viewport_data_default() {
    let data = ViewportData::default();
    assert_eq!(data.x, 0.0);
    assert_eq!(data.y, 0.0);
    assert_eq!(data.width, 0.0);
    assert_eq!(data.height, 0.0);
}

#[test]
fn test_shared_registry_set_viewport() {
    let registry = SharedViewportRegistry::new();

    // Set viewport with normalized coordinates
    registry.set_viewport("main", 0.0, 0.0, 1.0, 1.0);
    registry.set_viewport("pip", 0.75, 0.0, 0.25, 0.25);

    assert_eq!(registry.count(), 2);
}

#[test]
fn test_shared_registry_list_ids() {
    let registry = SharedViewportRegistry::new();

    registry.set_viewport("main", 0.0, 0.0, 1.0, 1.0);
    registry.set_viewport("pip", 0.75, 0.0, 0.25, 0.25);
    registry.set_viewport("sidebar", 0.0, 0.5, 0.2, 0.5);

    let ids = registry.list_ids();
    assert_eq!(ids.len(), 3);
    assert!(ids.contains(&"main".to_string()));
    assert!(ids.contains(&"pip".to_string()));
    assert!(ids.contains(&"sidebar".to_string()));
}

#[test]
fn test_shared_registry_remove() {
    let registry = SharedViewportRegistry::new();

    registry.set_viewport("main", 0.0, 0.0, 1.0, 1.0);
    registry.set_viewport("temp", 0.5, 0.5, 0.5, 0.5);

    assert_eq!(registry.count(), 2);
    assert!(registry.remove("temp"));
    assert_eq!(registry.count(), 1);
    assert!(!registry.remove("nonexistent"));
}

#[test]
fn test_shared_registry_count() {
    let registry = SharedViewportRegistry::new();
    assert_eq!(registry.count(), 0);

    registry.set_viewport("v1", 0.0, 0.0, 0.5, 0.5);
    assert_eq!(registry.count(), 1);

    registry.set_viewport("v2", 0.5, 0.0, 0.5, 0.5);
    assert_eq!(registry.count(), 2);
}
