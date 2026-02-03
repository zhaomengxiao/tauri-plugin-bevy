//! Tauri commands for the Bevy plugin.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{command, AppHandle, Manager, Runtime};

use crate::models::*;
use crate::BevyExt;
use crate::Result;

/// Global frame counter for frame tracking
static FRAME_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Update a single Bevy frame from the frontend.
/// This command is called via requestAnimationFrame to drive the Bevy render loop.
///
/// IMPORTANT: Bevy's app.update() must run on the main thread because:
/// 1. GPU rendering requires the window handle (NonSend resource)
/// 2. wgpu backend requires operations on the device creation thread
#[command]
pub(crate) async fn update_frame<R: Runtime>(app: AppHandle<R>) -> Result<u64> {
    // Check if the main window still exists before proceeding
    // This prevents errors when the window is being closed (0x80070578)
    let window_exists = app.get_webview_window("main").is_some();

    if !window_exists {
        // Window is closed, return gracefully without updating
        // This prevents "PostMessage failed" errors during shutdown
        return Ok(FRAME_COUNTER.fetch_add(1, Ordering::Relaxed));
    }

    let frame = FRAME_COUNTER.fetch_add(1, Ordering::Relaxed);

    // Use a channel to communicate between main thread and async context
    let (tx, rx) = std::sync::mpsc::channel::<Result<()>>();
    let tx = Arc::new(Mutex::new(tx));
    let app_clone = app.clone();

    // Run Bevy update on the main thread
    app.run_on_main_thread(move || {
        let result = app_clone.bevy().update_without_sleep();
        if let Err(e) = tx.lock().unwrap().send(result) {
            eprintln!("[BEVY ERROR] Failed to send update result: {:?}", e);
        }
    })
    .map_err(|e| crate::Error::Bevy(format!("Failed to run on main thread: {:?}", e)))?;

    // Wait for the result from the main thread
    match rx.recv() {
        Ok(result) => {
            result?;
            Ok(frame)
        }
        Err(e) => Err(crate::Error::Bevy(format!(
            "Failed to receive update result: {:?}",
            e
        ))),
    }
}

/// Query if Bevy runtime is ready.
#[command]
pub(crate) async fn is_bevy_ready<R: Runtime>(app: AppHandle<R>) -> Result<bool> {
    Ok(app.bevy().is_ready())
}

/// Update camera viewport for a specific viewport ID.
/// Supports optional clipping information for proper viewport truncation.
#[command]
pub(crate) async fn set_viewport<R: Runtime>(
    app: AppHandle<R>,
    config: ViewportConfig,
) -> Result<()> {
    // Check if clipping info is provided
    if config.is_clipped() {
        app.bevy().set_viewport_with_clipping(
            config.id.clone(),
            config.x,
            config.y,
            config.width,
            config.height,
            config.get_original_width(),
            config.get_original_height(),
            config.get_clip_offset_x(),
            config.get_clip_offset_y(),
        )
    } else {
        app.bevy()
            .set_viewport(config.id, config.x, config.y, config.width, config.height)
    }
}

/// Batch update multiple viewports in a single IPC call.
/// This is more efficient than calling set_viewport multiple times.
/// Supports optional clipping information for proper viewport truncation.
#[command]
pub(crate) async fn set_viewports_batch<R: Runtime>(
    app: AppHandle<R>,
    batch: BatchViewportConfig,
) -> Result<()> {
    let bevy = app.bevy();
    for config in batch.viewports {
        if config.is_clipped() {
            bevy.set_viewport_with_clipping(
                config.id.clone(),
                config.x,
                config.y,
                config.width,
                config.height,
                config.get_original_width(),
                config.get_original_height(),
                config.get_clip_offset_x(),
                config.get_clip_offset_y(),
            )?;
        } else {
            bevy.set_viewport(config.id, config.x, config.y, config.width, config.height)?;
        }
    }
    Ok(())
}

/// Inject keyboard input into Bevy from the frontend.
#[command]
pub(crate) async fn inject_keyboard<R: Runtime>(
    app: AppHandle<R>,
    key: String,
    pressed: bool,
) -> Result<()> {
    app.bevy().inject_keyboard(&key, pressed)
}

/// Inject keyboard input into Bevy for a specific viewport.
#[command]
pub(crate) async fn inject_keyboard_viewport<R: Runtime>(
    app: AppHandle<R>,
    key: String,
    pressed: bool,
    viewport_id: String,
) -> Result<()> {
    app.bevy()
        .inject_keyboard_viewport(&key, pressed, &viewport_id)
}

/// Inject mouse input into Bevy from the frontend.
#[command]
pub(crate) async fn inject_mouse<R: Runtime>(app: AppHandle<R>, input: MouseInput) -> Result<()> {
    app.bevy().inject_mouse(input)
}

/// Get the number of registered viewports.
#[command]
pub(crate) async fn get_viewport_count<R: Runtime>(app: AppHandle<R>) -> Result<usize> {
    Ok(app.bevy().viewport_count())
}

/// List all registered viewport IDs.
#[command]
pub(crate) async fn list_viewports<R: Runtime>(app: AppHandle<R>) -> Result<Vec<String>> {
    Ok(app.bevy().list_viewports())
}

/// Remove a viewport.
#[command]
pub(crate) async fn remove_viewport<R: Runtime>(app: AppHandle<R>, id: String) -> Result<bool> {
    Ok(app.bevy().remove_viewport(&id))
}

/// Legacy ping command (kept for compatibility).
#[command]
pub(crate) async fn ping<R: Runtime>(_app: AppHandle<R>, value: Option<String>) -> Result<String> {
    Ok(value.unwrap_or_else(|| "pong".to_string()))
}

/// Sync the Bevy window size with the Webview window size.
#[command]
pub(crate) async fn sync_window_size<R: Runtime>(
    app: AppHandle<R>,
    width: u32,
    height: u32,
) -> Result<()> {
    let (tx, rx) = std::sync::mpsc::channel::<Result<()>>();
    let tx = Arc::new(Mutex::new(tx));
    let app_clone = app.clone();

    app.run_on_main_thread(move || {
        let result = app_clone
            .bevy()
            .handle_window_event(tauri::WindowEvent::Resized(tauri::PhysicalSize::new(
                width, height,
            )));
        if let Err(e) = tx.lock().unwrap().send(result) {
            eprintln!(
                "[BEVY ERROR] Failed to send sync_window_size result: {:?}",
                e
            );
        }
    })
    .map_err(|e| crate::Error::Bevy(format!("Failed to run on main thread: {:?}", e)))?;

    match rx.recv() {
        Ok(result) => result,
        Err(e) => Err(crate::Error::Bevy(format!(
            "Failed to receive sync_window_size result: {:?}",
            e
        ))),
    }
}

/// Initialize the Bevy runtime.
/// This command triggers the Bevy runtime initialization on the main thread.
#[command]
pub(crate) async fn init_bevy<R: Runtime>(app: AppHandle<R>) -> Result<()> {
    // Get the main window
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| crate::Error::Bevy("No main window found".to_string()))?;

    // Use a channel to communicate between main thread and worker thread
    let (tx, rx) = std::sync::mpsc::channel::<Result<()>>();
    let tx = Arc::new(Mutex::new(tx));
    let app_clone = app.clone();

    app.run_on_main_thread(move || {
        let result = app_clone.bevy().init_runtime(window.clone());
        if let Err(e) = tx.lock().unwrap().send(result) {
            eprintln!("[BEVY ERROR] Failed to send init result: {:?}", e);
        }
    })
    .map_err(|e| crate::Error::Bevy(format!("Failed to run on main thread: {:?}", e)))?;

    // Wait for the result from the main thread
    match rx.recv() {
        Ok(result) => result,
        Err(e) => Err(crate::Error::Bevy(format!(
            "Failed to receive init result: {:?}",
            e
        ))),
    }
}

/// Reset the Bevy runtime to allow re-initialization after errors.
///
/// This command will:
/// - Drop the existing runtime (if any)
/// - Clear the bevy_ready flag
/// - Allow init_bevy to be called again
///
/// Use this when the runtime has encountered a panic or error
/// and needs to be re-initialized.
#[command]
pub(crate) async fn reset_runtime<R: Runtime>(app: AppHandle<R>) -> Result<()> {
    app.bevy().reset_runtime()
}

/// Get the current runtime state.
///
/// Returns information about whether the runtime is ready,
/// whether it exists, the current frame count, and viewport count.
#[command]
pub(crate) async fn get_runtime_state<R: Runtime>(app: AppHandle<R>) -> Result<RuntimeState> {
    Ok(app.bevy().get_runtime_state())
}

/// Set a camera preset for a viewport.
///
/// This sets the camera to a predefined configuration (front, top_down, side, etc.).
/// If the camera doesn't exist yet, the configuration is registered and will be
/// used when the camera is auto-created.
#[command]
pub(crate) async fn set_camera_preset<R: Runtime>(
    app: AppHandle<R>,
    request: SetCameraPresetRequest,
) -> Result<()> {
    app.bevy().set_camera_preset(&request.viewport_id, request.preset)
}

/// Set a camera transform for a viewport.
///
/// This directly sets the camera's position and orientation.
/// If the camera doesn't exist yet, the configuration is registered and will be
/// used when the camera is auto-created.
#[command]
pub(crate) async fn set_camera_transform<R: Runtime>(
    app: AppHandle<R>,
    request: SetCameraTransformRequest,
) -> Result<()> {
    app.bevy().set_camera_transform(&request.viewport_id, request.transform)
}

/// Get the current transform for a viewport's camera.
///
/// Returns None if the camera doesn't exist.
#[command]
pub(crate) async fn get_camera_transform<R: Runtime>(
    app: AppHandle<R>,
    request: GetCameraTransformRequest,
) -> Result<CameraTransformResponse> {
    let transform = app.bevy().get_camera_transform(&request.viewport_id)?;
    Ok(CameraTransformResponse {
        viewport_id: request.viewport_id,
        transform,
    })
}

/// Set keyboard focus to a specific viewport.
///
/// This determines which viewport receives keyboard input events.
/// Pass null as viewportId to clear focus.
#[command]
pub(crate) async fn set_viewport_focus<R: Runtime>(
    app: AppHandle<R>,
    request: SetViewportFocusRequest,
) -> Result<()> {
    app.bevy().set_viewport_focus(Some(request.viewport_id))
}

/// Get the current keyboard focus viewport.
///
/// Returns the viewport ID with keyboard focus, or null if no focus.
#[command]
pub(crate) async fn get_viewport_focus<R: Runtime>(app: AppHandle<R>) -> Result<Option<String>> {
    app.bevy().get_viewport_focus()
}

/// List entities in the scene.
///
/// @param request - Request with filter type ("named", "cameras", "all")
#[command]
pub(crate) async fn list_entities<R: Runtime>(
    app: AppHandle<R>,
    request: ListEntitiesRequest,
) -> Result<ListEntitiesResponse> {
    let entities = app.bevy().list_entities(&request.filter)?;
    Ok(ListEntitiesResponse { entities })
}
