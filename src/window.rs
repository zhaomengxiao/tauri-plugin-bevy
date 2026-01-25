//! Window handle bridging between Tauri and Bevy.

use bevy::ecs::system::SystemState;
use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;
use bevy::window::{RawHandleWrapper, RawHandleWrapperHolder, WindowResized, WindowScaleFactorChanged, WindowResolution, WindowWrapper};
use tauri::WebviewWindow;

/// Replace the Bevy window's raw handle with the Tauri window's handle.
///
/// This is the key system that bridges Tauri and Bevy rendering.
/// It replaces the placeholder window created by Bevy with the actual Tauri window,
/// allowing Bevy to render directly into the Tauri window.
pub fn replace_window_handle(
    mut commands: Commands,
    mut query: Query<(Entity, &'static RawHandleWrapperHolder, &mut Window)>,
    tauri_window: NonSend<WebviewWindow>,
) {
    let window_wrapper = WindowWrapper::new(tauri_window.clone());

    for (entity, handle_holder, mut window) in query.iter_mut() {
        if let Ok(handle_wrapper) = RawHandleWrapper::new(&window_wrapper) {
            // Replace the window handle with Tauri's window
            commands.entity(entity).insert(handle_wrapper.clone());
            *handle_holder.0.lock().unwrap() = Some(handle_wrapper);
        }

        // Sync the window resolution to match Tauri's window
        if let Ok(tauri_size) = tauri_window.inner_size() {
            window.resolution = WindowResolution::new(tauri_size.width, tauri_size.height);
        }
    }
}

/// Insert the Tauri window handle into Bevy's window entity.
///
/// This system runs at startup and extracts the raw window handle from the
/// Tauri WebviewWindow, making it available to Bevy's rendering system.
pub fn insert_window_handle(
    mut commands: Commands,
    query: Query<(Entity, Option<&'static RawHandleWrapperHolder>)>,
    tauri_window: NonSend<WebviewWindow>,
) {
    let window_wrapper = WindowWrapper::new(tauri_window.clone());

    for (entity, handle_holder) in query.iter() {
        if let Ok(handle_wrapper) = RawHandleWrapper::new(&window_wrapper) {
            commands.entity(entity).insert(handle_wrapper.clone());

            if let Some(handle_holder) = handle_holder {
                *handle_holder.0.lock().unwrap() = Some(handle_wrapper);
            }
        }
    }
}

/// Handle window resize events from Tauri.
///
/// Sends WindowResized events to Bevy to update the internal window resolution.
pub fn handle_window_resize(size: tauri::PhysicalSize<u32>, app: &mut App) {
    let mut event_writer_system_state: SystemState<(
        MessageWriter<WindowResized>,
        Query<(Entity, &mut Window)>,
    )> = SystemState::new(app.world_mut());

    let (mut window_resized, mut window_query) =
        event_writer_system_state.get_mut(app.world_mut());

    for (entity, mut window) in window_query.iter_mut() {
        window.resolution = WindowResolution::new(size.width, size.height);
        window_resized.write(WindowResized {
            window: entity,
            width: size.width as f32,
            height: size.height as f32,
        });
    }
}

/// Handle window scale factor changed events from Tauri.
///
/// Sends WindowScaleFactorChanged and WindowResized events to Bevy.
pub fn handle_window_factor_change(
    scale_factor: f64,
    new_inner_size: tauri::PhysicalSize<u32>,
    app: &mut App,
) {
    let mut event_writer_system_state: SystemState<(
        MessageWriter<WindowResized>,
        MessageWriter<WindowScaleFactorChanged>,
        Query<(Entity, &mut Window)>,
    )> = SystemState::new(app.world_mut());

    let (mut window_resized, mut window_scale_factor_changed, mut window_query) =
        event_writer_system_state.get_mut(app.world_mut());

    for (entity, mut window) in window_query.iter_mut() {
        window.resolution = WindowResolution::new(new_inner_size.width, new_inner_size.height);
        window_scale_factor_changed.write(WindowScaleFactorChanged {
            window: entity,
            scale_factor,
        });
        window_resized.write(WindowResized {
            window: entity,
            width: new_inner_size.width as f32,
            height: new_inner_size.height as f32,
        });
    }
}

/// Convert CSS pixels to physical pixels based on device pixel ratio.
pub fn css_to_physical_pixels(css_value: f32, scale_factor: f32) -> f32 {
    css_value * scale_factor
}

/// Convert physical pixels to CSS pixels based on device pixel ratio.
pub fn physical_to_css_pixels(physical_value: f32, scale_factor: f32) -> f32 {
    physical_value / scale_factor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_css_to_physical_pixels() {
        assert_eq!(css_to_physical_pixels(100.0, 2.0), 200.0);
        assert_eq!(css_to_physical_pixels(50.0, 1.5), 75.0);
    }

    #[test]
    fn test_physical_to_css_pixels() {
        assert_eq!(physical_to_css_pixels(200.0, 2.0), 100.0);
        assert_eq!(physical_to_css_pixels(75.0, 1.5), 50.0);
    }
}
