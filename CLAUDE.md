# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

**Table of Contents**

- [Project Overview](#project-overview)
- [Development Commands](#development-commands)
- [Architecture](#architecture)
  - [Core Design Principles](#core-design-principles)
  - [Plugin Structure](#plugin-structure)
  - [Key Types and Methods](#key-types-and-methods)
  - [Auto Camera System](#auto-camera-system)
  - [Data Flow Diagram](#data-flow-diagram)
  - [Scene Query API](#scene-query-api) ⭐ NEW
  - [Keyboard Camera Control System](#keyboard-camera-control-system) ⭐ NEW
- [Adding New Commands](#adding-new-commands)
- [Debug Logging](#debug-logging)
- [Permissions](#permissions)
- [Build System](#build-system)
- [Example App](#example-app)
- [Common Issues](#common-issues)
- [Critical Development Notes](#critical-development-notes)
  - [Window Transparency](#window-transparency) ⭐ CRITICAL
  - [Window Size Synchronization](#window-size-synchronization)
  - [Coordinate Systems](#coordinate-systems)
  - [Thread Safety](#thread-safety)
  - [Command Permissions](#command-permissions)
  - [Debugging](#debugging)
- [Performance Optimization](#performance-optimization)
- [Testing](#testing)
- [See Also](#see-also)

---

## Project Overview

Tauri Plugin bevy is a cross-platform Tauri 2.x plugin that integrates Bevy game engine functionality with Tauri applications. The plugin enables **multi-viewport rendering**, where Bevy 3D content can be rendered to multiple DOM elements within a single Tauri window.

> **📚 For detailed usage instructions, see [USER_MANUAL.md](USER_MANUAL.md)**

### Key Features

- **Multi-viewport rendering**: Render Bevy content to multiple canvas/div elements in the frontend
- **External frame control**: Bevy's update loop is controlled externally by the plugin
- **Tauri window integration**: Uses the existing Tauri window rather than creating a new Bevy window
- **Keyboard input forwarding**: Forward keyboard events from frontend to Bevy
- **Mouse input/picking**: Per-viewport mouse interactions (hover, click, drag)
- **Keyboard focus management**: Control which viewport receives keyboard input ⭐ NEW
- **Keyboard camera control**: WASD-style camera movement with mouse drag rotation ⭐ NEW
- **Camera management API**: Frontend control over camera presets and transforms ⭐ NEW
- **Scene query API**: Query and list Bevy entities from the frontend ⭐ NEW
- **Auto camera lifecycle**: Automatically create and cleanup cameras for viewports ⭐ NEW
- **Runtime reset**: Error recovery through runtime reset ⭐ NEW
- **Normalized coordinates**: Viewport positions use 0-1 normalized coordinates for DPI independence
- **Batch viewport updates**: Efficient IPC calls for multiple viewports
- **Window size synchronization**: Automatic window resize handling

## Development Commands

### Building the Plugin

```bash
# Build Rust code
cargo build

# Build TypeScript/JavaScript guest API
pnpm build
# or
npm run build

# Full build (for publishing)
pnpm prepublishOnly
```

### Development with Example App

The example application in `examples/tauri-app/` is used for testing and development:

```bash
cd examples/tauri-app

# Install dependencies
pnpm install

# Run in development mode (Tauri + Vite dev server)
pnpm tauri dev

# Build for production
pnpm tauri build
```

### Rust Commands

```bash
cargo check          # Quick compile check
cargo test           # Run tests
cargo build --release   # Release build
```

## Architecture

### Core Design Principles

1. **Interior Mutability**: The Bevy runtime uses `Arc<Mutex<Option<BevyRuntime>>>` to allow initialization from immutable command handlers
2. **NonSend Window Handle**: The Tauri window is stored as a `NonSend` resource in Bevy since it's not thread-safe
3. **Primary Window None**: Bevy is configured with `primary_window: None` to avoid creating a duplicate window
4. **Normalized Coordinates**: Viewport positions are stored as 0-1 normalized coordinates relative to the window

### Plugin Structure

The plugin is organized into three distinct layers:

#### Directory Structure

```
src/
├── lib.rs              # Plugin entry point, exports
├── models.rs           # IPC request/response models
├── error.rs            # Error types
├── commands.rs         # Tauri command handlers
│
├── api/                # Shared API layer (desktop/mobile 共用)
│   ├── mod.rs
│   ├── viewport.rs     # Viewport management functions
│   ├── camera.rs       # Camera control functions
│   ├── scene.rs        # Scene query functions
│   └── ticker.rs       # Frame rate helper
│
├── bevy/               # Bevy engine layer (操作 Bevy ECS 的代码)
│   ├── mod.rs
│   ├── runtime.rs      # BevyRuntime wrapper
│   ├── viewport.rs     # ViewportRegistry, ViewportId, update_viewport system
│   ├── viewport_input.rs # ViewportInputState, input event handling
│   ├── auto_camera.rs  # Auto camera creation system
│   ├── scene.rs        # Scene query functions
│   └── window.rs       # Window handle bridging
│
├── desktop/            # Desktop platform specific (平台特定代码)
│   ├── mod.rs          # Bevy<R> struct + platform-specific methods
│   └── input.rs        # Input injection (keyboard/mouse/focus)
│
└── mobile/             # Mobile platform specific (待开发)
    └── mod.rs          # Placeholder implementation
```

#### Layer Responsibilities

| Layer | Responsibility | Example Contents |
|-------|---------------|------------------|
| **Root** | Plugin entry point and IPC | `lib.rs`, `commands.rs`, `models.rs`, `error.rs` |
| **api/** | Shared business logic | `set_viewport()`, `set_camera_preset()`, `list_entities()` |
| **bevy/** | Bevy ECS operations | `ViewportRegistry` resource, `update_viewport` system |
| **desktop/** | Desktop platform API | `Bevy<R>` struct, `init_runtime()`, `handle_window_event()` |
| **mobile/** | Mobile platform API | Placeholder for future native plugin |

#### File Purposes

| File | Purpose |
|------|---------|
| `lib.rs` | Plugin entry, exports, `BevyExt` trait, `AppCustomizer` type |
| `commands.rs` | Tauri command handlers (IPC entry points) |
| `models.rs` | Serde request/response models for IPC |
| `error.rs` | Error types (`Error::Bevy`, `Error::BevyNotReady`, etc.) |
| `api/viewport.rs` | `set_viewport()`, `set_viewport_with_clipping()` functions |
| `api/camera.rs` | `set_camera_preset()`, `set_camera_transform()` functions |
| `api/scene.rs` | `list_entities()` function |
| `api/ticker.rs` | `BevyFrameTicker` frame rate helper |
| `bevy/runtime.rs` | Core `BevyRuntime` struct wrapping Bevy `App` |
| `bevy/viewport.rs` | `ViewportRegistry`, `ViewportData`, `update_viewport` system |
| `bevy/viewport_input.rs` | `ViewportInputState`, `ViewportInputPlugin`, `sync_mouse_to_picking` |
| `bevy/auto_camera.rs` | `CameraConfigRegistry`, `auto_create_cameras`, `auto_remove_cameras` |
| `bevy/scene.rs` | `EntityInfo`, `SceneQueryCache`, `list_named_entities`, `list_cameras` |
| `bevy/window.rs` | Window handle bridging between Tauri and Bevy |
| `desktop/mod.rs` | `Bevy<R>` struct, init_runtime, update_without_sleep, reset_runtime |
| `desktop/input.rs` | `inject_keyboard()`, `inject_mouse()`, focus management |
| `mobile/mod.rs` | Mobile placeholder (future native plugin integration) |

> **Note**: Demo scene code has been moved to `examples/tauri-app/src-tauri/src/bevy_plugin/` to decouple the plugin core from application-specific logic.

### Key Types and Methods

#### `Bevy<R>` (Desktop Implementation)

Located in [`src/desktop/mod.rs`](src/desktop/mod.rs), this is the main plugin state managed by Tauri.

```rust
pub struct Bevy<R: Runtime> {
    app: AppHandle<R>,
    runtime: Arc<Mutex<Option<BevyRuntime>>>,  // Interior mutability
    viewport_registry: SharedViewportRegistry,
    options: BevyPluginOptions,
    bevy_ready: Arc<Mutex<bool>>,
    app_customizer: Option<SyncAppCustomizer>,  // For custom Bevy plugins
}
```

**Key Methods:**
- `is_ready(&self) -> bool` - Check if Bevy runtime is initialized
- `init_runtime(&self, window: WebviewWindow<R>) -> Result<()>` - Initialize Bevy runtime
- `set_viewport(&self, id: String, x, y, width, height: f32) -> Result<()>` - Update viewport configuration
- `inject_keyboard(&self, key: &str, pressed: bool) -> Result<()>` - Inject keyboard input
- `viewport_count(&self) -> usize` - Get number of registered viewports
- `list_viewports(&self) -> Vec<String>` - List all viewport IDs
- `remove_viewport(&self, id: &str) -> bool` - Remove a viewport

#### `BevyRuntime`

Located in [`src/bevy/runtime.rs`](src/bevy/runtime.rs), wraps a Bevy `App` with external frame control.

```rust
pub struct BevyRuntime {
    app: App,
    frame_count: u64,
}
```

**Key Methods:**
- `new<R: Runtime>(window: WebviewWindow<R>, viewport_registry: Arc<Mutex<ViewportRegistry>>, app_customizer: Option<AppCustomizer>) -> Self` - Create runtime with optional app customizer
- `update_without_sleep(&mut self)` - Update Bevy without internal sleep
- `handle_window_event(&mut self, event: tauri::WindowEvent)` - Handle window resize/DPI changes
- `inject_keyboard_input(&mut self, key: &str, pressed: bool)` - Inject keyboard input into Bevy
- `inject_mouse(&mut self, input: MouseInput)` - Inject mouse input for a viewport ⭐ NEW

### Mouse Input/Picking System ⭐ NEW

The plugin includes a complete mouse input system that enables picking interactions (hover, click, drag) in multi-viewport scenarios.

**Key Components:**

| Component | Location | Purpose |
|-----------|----------|---------|
| `ViewportInputPlugin` | `src/bevy/viewport_input.rs` | Plugin registering input systems |
| `ViewportInputState` | `src/bevy/viewport_input.rs` | Resource storing per-viewport input state |
| `sync_mouse_to_picking` | `src/bevy/viewport_input.rs` | System syncing input to Bevy's picking |
| `BevyMouseInputManager` | `guest-js/index.ts` | Frontend API for mouse listeners |

#### Coordinate System Conversion

**Critical**: The frontend sends viewport-relative normalized coordinates (0-1 within the viewport element), but Bevy needs window-relative normalized coordinates (0-1 within the window).

**Conversion Formula**:
```rust
// In inject_mouse()
let window_normalized_pos = if let Some((vx, vy, vw, vh)) = viewport_rect {
    let x = input.x.clamp(0.0, 1.0);  // viewport-relative (0-1)
    let y = input.y.clamp(0.0, 1.0);
    let wx = vx + x * vw;  // convert to window-relative
    let wy = vy + y * vh;
    Vec2::new(wx, wy)
} else {
    Vec2::new(input.x, input.y)  // fallback
};
```

**Example**:
- Viewport rect: `(x: 0.5, y: 0.0, width: 0.5, height: 1.0)` (right half of screen)
- Mouse at center of viewport: `(x: 0.5, y: 0.5)` in viewport-relative coords
- Window-relative: `(0.5 + 0.5*0.5, 0.0 + 0.5*1.0) = (0.75, 0.5)`

#### ViewportInputState Resource

```rust
#[derive(Resource, Default)]
pub struct ViewportInputState {
    /// Current mouse position per viewport (normalized coordinates)
    pub mouse_position: HashMap<String, Vec2>,
    /// Current mouse button state per viewport
    pub mouse_buttons: HashMap<String, HashMap<ViewportMouseButton, bool>>,
    /// Which viewport is currently hovered by the mouse
    pub hovered_viewport: Option<String>,
    /// The last mouse event received (for systems to poll)
    pub last_mouse_event: Option<ViewportMouseEvent>,
    /// The last keyboard event received
    pub last_keyboard_event: Option<ViewportKeyboardEvent>,
}
```

#### sync_mouse_to_picking System

This system bridges viewport input to Bevy's picking system:

```rust
fn sync_mouse_to_picking(
    input_state: Res<ViewportInputState>,
    mut pointer_inputs: MessageWriter<PointerInput>,
    q_window: Query<(Entity, &Window), With<PrimaryWindow>>,
    mut previous_button_state: Local<HashMap<ViewportMouseButton, bool>>,
    mut previous_mouse_pos: Local<Vec2>,
) {
    // Get the hovered viewport's mouse position
    let hovered_id = input_state.hovered_viewport.clone().unwrap_or_default();

    if let Some(normalized_pos) = input_state.mouse_position.get(&hovered_id) {
        // Convert to physical pixels
        let physical_pos = Vec2::new(
            normalized_pos.x * window_size.x as f32,
            normalized_pos.y * window_size.y as f32,
        );

        // Calculate delta for drag events
        let delta = physical_pos - *previous_mouse_pos;
        *previous_mouse_pos = physical_pos;

        // Send move event with delta (enables dragging)
        pointer_inputs.write(PointerInput {
            pointer_id: PointerId::Mouse,
            location: location.clone(),
            action: PointerAction::Move { delta },
        });

        // Check for button state changes and send press/release events
        if let Some(buttons) = input_state.mouse_buttons.get(&hovered_id) {
            for (button, &current_pressed) in buttons {
                let previous_pressed = *previous_button_state.get(button).unwrap_or(&false);

                if current_pressed != previous_pressed {
                    let pointer_button = button.to_pointer_button();

                    if current_pressed {
                        pointer_inputs.write(PointerInput {
                            pointer_id: PointerId::Mouse,
                            location: location.clone(),
                            action: PointerAction::Press(pointer_button),
                        });
                    } else {
                        pointer_inputs.write(PointerInput {
                            pointer_id: PointerId::Mouse,
                            location: location.clone(),
                            action: PointerAction::Release(pointer_button),
                        });
                    }

                    previous_button_state.insert(*button, current_pressed);
                }
            }
        }
    }
}
```

**Key Features**:
- Tracks previous button state to detect Press/Release transitions
- Tracks previous mouse position to calculate delta for dragging
- Only sends events for the currently hovered viewport

#### Frontend Integration

**BevyMouseInputManager** attaches mouse listeners to viewport elements:

```typescript
import { createBevyIntegration } from 'tauri-plugin-bevy-api'

const bevy = await createBevyIntegration()

// Register viewport AND attach mouse listeners
bevy.viewports.registerViewport('main', viewportElement)
bevy.mouseInput.attachViewportMouseListeners('main', viewportElement)
```

**Frontend calculates viewport-relative coordinates**:
```typescript
private handleMouseEvent(event: MouseEvent, viewportId: string): void {
    const rect = this.elements.get(viewportId)?.getBoundingClientRect();
    if (!rect) return;

    // Calculate viewport-relative normalized coordinates (0-1)
    const x = (event.clientX - rect.left) / rect.width;
    const y = (event.clientY - rect.top) / rect.height;

    // Send to backend
    injectMouse({
        viewport_id: viewportId,
        x, y,
        button: event.button === 0 ? 'Left' : event.button === 2 ? 'Right' : null,
        pressed: event.type !== 'mouseup',
        event_type: event.type,
    });
}
```

#### Debugging Mouse Input

Enable debug logging in [bevy/runtime.rs](src/bevy/runtime.rs):
```rust
eprintln!("[BEVY DEBUG] Mouse coord: viewport({})=({:.3},{:.3}) -> window=({:.3},{:.3}) [viewport rect=({:.3},{:.3},{:.3},{:.3})]",
    viewport_id, x, y, wx, wy, vx, vy, vw, vh);
```

Common issues:
- **No hover response**: Check if `attachViewportMouseListeners()` was called
- **Click not working**: Check button state tracking in `sync_mouse_to_picking`
- **Drag not working**: Check if delta is being calculated correctly
- **Wrong position**: Check coordinate conversion in `inject_mouse()`

#### Bevy 0.18 Picking API Notes

The system uses Bevy 0.18's picking API:
- `PointerInput` - Event sent to the picking system
- `PointerId::Mouse` - Identifier for mouse pointer
- `PointerAction::Move { delta }` - Movement with delta for dragging
- `PointerAction::Press(button)` - Button pressed
- `PointerAction::Release(button)` - Button released
- `PointerButton::Primary/Secondary/Middle` - Button identifiers

**Safety:** `BevyRuntime` is marked `Send + Sync` but the actual Bevy `App` is not thread-safe. All access must occur on the main thread.

#### `ViewportRegistry` and Multi-Viewport System

Located in [`src/bevy/viewport.rs`](src/bevy/viewport.rs).

```rust
#[derive(Resource, Default)]
pub struct ViewportRegistry {
    pub viewports: HashMap<String, Arc<Mutex<ViewportData>>>,
}

#[derive(Debug, Clone, Default)]
pub struct ViewportData {
    pub x: f32, pub y: f32, pub width: f32, pub height: f32,  // Normalized 0-1
    pub original_width: f32,      // Original element size before clipping
    pub original_height: f32,
    pub clip_offset_x: f32,       // Portion clipped from left (0-1 relative to original)
    pub clip_offset_y: f32,       // Portion clipped from top
}

#[derive(Component, Clone, Debug)]
pub struct ViewportId(pub String);  // Component attached to camera entities

#[derive(Component)]
pub struct EditorCamera;  // Marker component for cameras that need viewport updates
```

**The `update_viewport` system** runs each frame to update camera viewports based on the registry:
- Iterates over cameras with `EditorCamera` and `ViewportId` components
- Looks up viewport data from the registry
- Updates the camera's viewport with physical pixel coordinates
- **For clipped viewports**: Uses `sub_camera_view` to render the full scene at original size but display only the visible portion

### Initialization Flow

1. Plugin is registered in Tauri app with `init()` or `init_with_options()`
2. Frontend calls `initBevy()` command
3. `init_bevy` command gets the main window and calls `app.bevy().init_runtime(window)`
4. `init_runtime_internal` creates `BevyRuntime::new()`
5. **If `app_customizer` is provided**, it's called before `app.finish()` to register custom plugins and systems
6. Bevy app is built with core plugins, systems
7. `app.finish()` and `app.cleanup()` complete initialization
8. `bevy-ready` event is emitted
9. Frontend can now register viewports and control rendering

> **Bevy 0.18 Plugin Constraint**: Bevy 0.18 removed support for dynamic plugin loading (deprecated in 0.14, removed in 0.15). All plugins must be registered during app initialization. The `AppCustomizer` callback mechanism provides a way to register application-specific plugins before `app.finish()` is called.

### Custom Bevy Plugins (AppCustomizer) ⭐ NEW

The plugin supports custom Bevy application code through the `AppCustomizer` callback mechanism. This allows applications to register their own Bevy plugins, systems, and resources during initialization.

**Key Types** (in `src/lib.rs`):

```rust
/// Callback type for customizing the Bevy app during initialization.
/// Called before app.finish() to allow plugin registration.
pub type AppCustomizer = Box<dyn FnOnce(&mut bevy::prelude::App) + Send + 'static>;

/// Thread-safe wrapper for AppCustomizer using Arc<Mutex<>>
#[derive(Default, Clone)]
pub struct SyncAppCustomizer(pub std::sync::Arc<std::sync::Mutex<Option<AppCustomizer>>>);

pub struct BevyPluginOptions {
    pub target_fps: u32,
    pub transparent: bool,
    pub enable_event_loop_integration: bool,
    pub app_customizer: Option<SyncAppCustomizer>,  // NEW
}
```

**Usage Example**:

In your Tauri app's `src-tauri/src/lib.rs`:

```rust
mod bevy_plugin;  // Your custom Bevy plugin module

use bevy::prelude::*;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_bevy::init_with_options(
            tauri_plugin_bevy::BevyPluginOptions::default()
                .with_app_customizer(|app: &mut App| {
                    // Register your custom Bevy plugins here
                    app.add_plugins(bevy_plugin::MyCustomPlugin);
                    app.add_systems(Startup, my_setup_system);
                    app.add_systems(Update, my_update_system);
                })
        ))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**Creating a Custom Plugin**:

In `src-tauri/src/bevy_plugin/plugin.rs`:

```rust
use bevy::prelude::*;

pub struct MyCustomPlugin;

impl Plugin for MyCustomPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_scene);
        app.add_systems(Update, animate_objects);
    }
}
```

**Thread Safety Note**: The `AppCustomizer` is wrapped in `SyncAppCustomizer` (using `Arc<Mutex<>>`) because the `FnOnce` trait is not `Sync`. This wrapper allows the callback to be safely stored and transferred between threads in the Tauri plugin state.

### Guest API (TypeScript)

The `guest-js/index.ts` file provides the frontend API:

**Low-Level Commands:**
- `isBevyReady()` - Query if Bevy is initialized
- `initBevy()` - Initialize Bevy runtime
- `setViewport(config)` - Update viewport configuration
- `injectKeyboard(input)` - Inject keyboard input
- `injectMouse(input)` - Inject mouse input for a viewport
- `getViewportCount()` - Get viewport count
- `listViewports()` - List viewport IDs
- `removeViewport(id)` - Remove a viewport
- `syncWindowSize()` - Sync window size with Bevy
- `resetRuntime()` - Reset Bevy runtime for error recovery ⭐ NEW
- `getRuntimeState()` - Get current runtime state ⭐ NEW
- `setCameraPreset(id, preset)` - Set camera preset for viewport ⭐ NEW
- `setCameraTransform(id, transform)` - Set custom camera transform ⭐ NEW
- `getCameraTransform(id)` - Get camera transform ⭐ NEW
- `setViewportFocus(id)` - Set keyboard focus viewport ⭐ NEW
- `getViewportFocus()` - Get current focus viewport ⭐ NEW
- `listEntities(filter?)` - List scene entities ⭐ NEW

**High-Level API:**
- `BevyViewportManager` - Auto-tracking viewport manager with ResizeObserver
- `BevyInputManager` - Keyboard event listener manager
- `BevyMouseInputManager` - Per-viewport mouse event listener manager
- `BevyCameraManager` - Camera configuration manager ⭐ NEW
- `BevySceneManager` - Scene query manager ⭐ NEW
- `createBevyIntegration()` - Factory function that creates all managers

### Auto Camera System ⭐ NEW

The plugin includes an automatic camera creation and cleanup system that simplifies viewport management.

**Key Components:**

| Component | Location | Purpose |
|-----------|----------|---------|
| `CameraConfigRegistry` | `src/bevy/auto_camera.rs` | Stores camera configurations per viewport |
| `DefaultCameraConfig` | `src/bevy/auto_camera.rs` | Predefined camera presets |
| `auto_create_cameras` | `src/bevy/auto_camera.rs` | System that creates cameras for new viewports |
| `auto_remove_cameras` | `src/bevy/auto_camera.rs` | System that removes cameras when viewports are removed |

**Camera Presets:**

```rust
// Available presets
DefaultCameraConfig::front()      // Front-facing view
DefaultCameraConfig::top_down()   // Top-down view
DefaultCameraConfig::side()       // Side view
DefaultCameraConfig::isometric()  // Isometric view
DefaultCameraConfig::corner()     // Corner diagonal view
```

**How It Works:**

1. Frontend registers a viewport with `registerViewport(id, element)`
2. `setViewport` command adds the viewport to `ViewportRegistry`
3. `auto_create_cameras` system detects new viewport IDs
4. System creates a camera entity with:
   - `ViewportId(id)` component
   - `EditorCamera` marker component
   - Camera from `CameraConfigRegistry` or default config
5. `update_viewport` system updates the camera's viewport rect each frame
6. When viewport is removed, `auto_remove_cameras` automatically despawns the camera ⭐ NEW

**Custom Camera Configuration:**

```rust
// In your Bevy app setup
fn setup_custom_cameras(mut registry: ResMut<CameraConfigRegistry>) {
    registry.register(
        "my_preset".to_string(),
        DefaultCameraConfig {
            position: Vec3::new(10.0, 10.0, 10.0),
            look_at: Vec3::ZERO,
            up: Vec3::Y,
            order: 5,
        }
    );
}
```

**Frontend Camera Control** ⭐ NEW:

The `BevyCameraManager` class provides TypeScript API for camera configuration:

```typescript
import { BevyCameraManager, CameraPresets } from 'tauri-plugin-bevy-api'

const cameras = new BevyCameraManager()

// Set preset
await cameras.setPreset('main', CameraPresets.ISOMETRIC)

// Set custom transform
await cameras.setTransform('main', {
  position: [10, 10, 10],
  lookAt: [0, 0, 0]
})

// Get current transform
const transform = await cameras.getTransform('main')
```

### Data Flow Diagram ⭐ NEW

```
┌─────────────────────────────────────────────────────────────────┐
│                        Frontend (Browser)                      │
│                                                                  │
│  ┌──────────────┐        ┌──────────────────┐                  │
│  │ DOM Element  │───────→│ ViewportManager  │                  │
│  │ (div/canvas) │        │ (TypeScript)     │                  │
│  └──────────────┘        └────────┬─────────┘                  │
│                                   │                             │
│                                   │ registerViewport()          │
│                                   ↓                             │
│                           ┌──────────────────┐                  │
│                           │ setViewport()   │                   │
│                           │ IPC Command     │                   │
│                           └────────┬─────────┘                  │
└───────────────────────────────────┼─────────────────────────────┘
                                    │ IPC Call
                                    ↓
┌─────────────────────────────────────────────────────────────────┐
│                        Rust Backend (Tauri)                     │
│                                                                  │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │                    Tauri Command Layer                  │    │
│  │  ┌───────────────────────────────────────────────────┐  │    │
│  │  │ init_bevy, set_viewport, update_frame, etc.      │  │    │
│  │  └───────────────────────┬───────────────────────────┘  │    │
│  └──────────────────────────┼──────────────────────────────┘    │
│                             │                                   │
│                             ↓                                   │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │                  Bevy<R> Plugin State                  │    │
│  │  ┌───────────────────────────────────────────────────┐  │    │
│  │  │ viewport_registry: SharedViewportRegistry         │  │    │
│  │  │   - ViewportRegistry (Bevy Resource)              │  │    │
│  │  │   - HashMap<String, ViewportData>                │  │    │
│  │  │   - Stores normalized coordinates (0-1)          │  │    │
│  │  └───────────────────────────────────────────────────┘  │    │
│  └──────────────────────────┼──────────────────────────────┘    │
│                             │                                   │
│                             ↓                                   │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │                     BevyRuntime                         │    │
│  │  ┌───────────────────────────────────────────────────┐  │    │
│  │  │ Bevy App                                          │  │    │
│  │  │  ┌─────────────────────────────────────────────┐  │  │    │
│  │  │  │ Systems:                                    │  │  │    │
│  │  │  │  - auto_create_cameras (creates cameras)     │  │  │    │
│  │  │  │  - update_viewport (updates viewport rect)   │  │  │    │
│  │  │  │  - rotate_cube (demo animation)              │  │  │    │
│  │  │  └─────────────────────────────────────────────┘  │  │    │
│  │  │                                                   │  │    │
│  │  │  Camera Entities:                                  │  │    │
│  │  │  ┌─────────────────────────────────────────────┐  │  │    │
│  │  │  │ Camera1                    Camera2          │  │  │    │
│  │  │  │  - ViewportId("main")       - ViewportId("pip")│ │ │    │
│  │  │  │  - EditorCamera              - EditorCamera  │  │  │    │
│  │  │  │  - Camera3dBundle            - Camera3dBundle│  │  │    │
│  │  │  └─────────────────────────────────────────────┘  │  │    │
│  │  └───────────────────────────────────────────────────┘  │    │
│  └──────────────────────────┼──────────────────────────────┘    │
│                             │                                   │
│                             ↓                                   │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │                   Rendering Pipeline                    │    │
│  │  ┌───────────────────────────────────────────────────┐  │    │
│  │  │ Camera renders to viewport rectangle on surface   │  │    │
│  │  │                                                    │  │    │
│  │  │  ┌─────────────────────────────────────────┐     │  │    │
│  │  │  │         Tauri Window Surface            │     │  │    │
│  │  │  │  ┌─────────┐          ┌─────────┐        │     │  │    │
│  │  │  │  │ Viewport1│          │ Viewport2│        │     │  │    │
│  │  │  │  │ (main)   │          │ (pip)    │        │     │  │    │
│  │  │  │  └─────────┘          └─────────┘        │     │  │    │
│  │  │  └─────────────────────────────────────────┘     │  │    │
│  │  └───────────────────────────────────────────────────┘  │    │
│  └─────────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────────┘
```

**Key Data Structures:**

```rust
// Viewport registry (shared between Tauri and Bevy)
pub struct ViewportRegistry {
    pub viewports: HashMap<String, Arc<Mutex<ViewportData>>>,
}

pub struct ViewportData {
    pub x: f32,      // Normalized X (0-1)
    pub y: f32,      // Normalized Y (0-1)
    pub width: f32,  // Normalized width (0-1)
    pub height: f32, // Normalized height (0-1)
}

// Camera components
#[derive(Component)]
pub struct ViewportId(pub String);

#[derive(Component)]
pub struct EditorCamera;
```

### Scene Query API ⭐ NEW

The plugin includes a scene query system that allows the frontend to inspect and query Bevy entities.

**Key Components:**

| Component | Location | Purpose |
|-----------|----------|---------|
| `EntityInfo` | `src/bevy/scene.rs` | Serializable entity information |
| `SceneQueryCache` | `src/bevy/scene.rs` | Resource for caching query results |
| `SceneQueryPlugin` | `src/bevy/scene.rs` | Plugin registering scene query resources |
| `list_named_entities` | `src/bevy/scene.rs` | Function to list entities with names |
| `list_cameras` | `src/bevy/scene.rs` | Function to list camera entities |

**EntityInfo Structure:**

```rust
pub struct EntityInfo {
    pub id: String,           // Entity ID as string
    pub name: Option<String>, // Entity name if present
}
```

**Frontend Scene Query API:**

```typescript
import { BevySceneManager } from 'tauri-plugin-bevy-api'

const scene = new BevySceneManager()

// List all named entities
const entities = await scene.listNamed()

// List all cameras
const cameras = await scene.listCameras()

// Find entity by name
const cube = await scene.findByName('Cube')

// Get entity by ID
const entity = await scene.getById('123')
```

**Use Cases:**
- Scene browser and hierarchy view
- Entity picker for editor tools
- Runtime debugging and inspection
- Entity search functionality

### Keyboard Camera Control System ⭐ NEW

The plugin includes a keyboard-controlled camera system for WASD-style camera movement and mouse drag rotation. This demonstrates how to create interactive camera controls in multi-viewport scenarios.

**Key Components:**

| Component | Location | Purpose |
|-----------|----------|---------|
| `KeyboardControlled` | `examples/tauri-app/src-tauri/src/bevy_plugin/keyboard_camera.rs` | Marker component for keyboard-controllable cameras |
| `CameraRotationState` | `examples/tauri-app/src-tauri/src/bevy_plugin/keyboard_camera.rs` | Resource tracking mouse drag state |
| `KeyboardCameraPlugin` | `examples/tauri-app/src-tauri/src/bevy_plugin/keyboard_camera.rs` | Plugin registering keyboard camera systems |
| `move_keyboard_controlled_cameras` | `examples/tauri-app/src-tauri/src/bevy_plugin/keyboard_camera.rs` | System for WASD movement |
| `rotate_keyboard_controlled_cameras` | `examples/tauri-app/src-tauri/src/bevy_plugin/keyboard_camera.rs` | System for mouse drag rotation |

**Controls:**

| Key | Action |
|-----|--------|
| **W** | Move forward |
| **S** | Move backward |
| **A** | Move left |
| **D** | Move right |
| **Q** | Move down |
| **E** | Move up |
| **Shift** | Sprint (3x speed) |
| **Left-click + Drag** | Rotate camera |

**How It Works:**

1. The `add_keyboard_controlled_to_cameras` system automatically adds the `KeyboardControlled` component to all cameras with the `EditorCamera` marker
2. The `move_keyboard_controlled_cameras` system reads the global `ButtonInput<KeyCode>` resource and moves cameras based on WASD/QE keys
3. Only the camera with keyboard focus (from `ViewportInputState::keyboard_focus`) responds to keyboard input
4. The `rotate_keyboard_controlled_cameras` system reads mouse drag events from `ViewportInputState` and rotates the focused camera

**Implementation Example:**

```rust
// In your custom Bevy plugin
use bevy::prelude::*;
use tauri_plugin_bevy::{ViewportInputState, ViewportId, EditorCamera};

pub struct KeyboardControlled {
    pub speed: f32,
    pub enable_rotation: bool,
}

fn move_keyboard_controlled_cameras(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    input_state: Res<ViewportInputState>,
    mut cameras: Query<(&ViewportId, &mut Transform, &KeyboardControlled)>,
) {
    let dt = time.delta_secs();
    let focused_viewport = input_state.get_keyboard_focus();

    for (viewport_id, mut transform, controller) in cameras.iter_mut() {
        // Only move if this viewport has focus
        if focused_viewport.map(|v| v != &viewport_id.0).unwrap_or(true) {
            continue;
        }

        // Calculate movement direction from WASD keys
        let mut move_dir = Vec3::ZERO;
        if keyboard.pressed(KeyCode::KeyW) { move_dir.z -= 1.0; }
        if keyboard.pressed(KeyCode::KeyS) { move_dir.z += 1.0; }
        if keyboard.pressed(KeyCode::KeyA) { move_dir.x -= 1.0; }
        if keyboard.pressed(KeyCode::KeyD) { move_dir.x += 1.0; }

        if move_dir != Vec3::ZERO {
            let forward = transform.forward();
            let right = transform.right();
            let movement = forward * move_dir.z + right * move_dir.x;
            transform.translation += movement.normalize() * controller.speed * dt;
        }
    }
}
```

**Frontend Integration:**

```typescript
import { createBevyIntegration } from 'tauri-plugin-bevy-api'

const bevy = await createBevyIntegration()

// Register viewport
bevy.viewports.registerViewport('main', viewportElement)
bevy.mouseInput.attachViewportMouseListeners('main', viewportElement)

// Attach global keyboard listeners
bevy.input.attachKeyboardListeners()

// Set initial focus to main viewport
bevy.input.setViewportFocus('main')

// Click to change focus
viewportElement.addEventListener('click', () => {
  bevy.input.setViewportFocus('main')
})
```

---

---

## Adding New Commands

1. Define request/response models in `src/models.rs`
2. Add the command handler in `src/commands.rs` (use `eprintln!` for debug logging)
3. Register the command in `src/lib.rs` via `tauri::generate_handler!`
4. Add TypeScript wrapper functions in `guest-js/index.ts`
5. Add permissions to `permissions/default.toml` following `allow-{command}` pattern
6. Update `build.rs` COMMANDS array if applicable

## Debug Logging

The plugin uses `eprintln!` for debug logging to stderr. Key debug points:
- `[BEVY DEBUG]` prefix for informational messages
- `[BEVY ERROR]` prefix for error messages
- Logs appear in the terminal when running `pnpm tauri dev`

## Permissions

The plugin uses Tauri's capability system. Default permissions are in `permissions/default.toml`:
- `allow-is-bevy-ready`
- `allow-init-bevy`
- `allow-set-viewport`
- `allow-inject-keyboard`
- `allow-get-viewport-count`
- `allow-list-viewports`
- `allow-remove-viewport`
- `allow-ping` (legacy)

## Build System

- **Rollup** bundles TypeScript from `guest-js/index.ts` into `dist-js/`
- **Cargo** manages Rust dependencies (Bevy 0.18, wgpu 27)
- **`build.rs`** defines mobile plugin commands

## Example App

The example app uses Svelte + Vite:
- References plugin via `file:../../` in `package.json`
- Changes to plugin require `pnpm build` in root
- Then `pnpm install` in examples/tauri-app to pick up changes

**Custom Bevy Plugin**: The example app includes a demo Bevy plugin in `src-tauri/src/bevy_plugin/` that demonstrates how to:
- Create a standard Bevy `Plugin` implementation
- Register systems for scene setup and updates
- Integrate with the plugin via `with_app_customizer()`

This serves as a reference for creating your own application-specific Bevy plugins.

## Common Issues

### Bevy Not Initializing
- Check debug logs in terminal
- Verify main window exists before `initBevy()` call
- Ensure Bevy plugins are configured correctly

### Viewport Not Rendering
- Verify viewport ID matches between frontend and Bevy camera
- Check normalized coordinates are 0-1 range
- Ensure camera has `EditorCamera` and `ViewportId` components

### Keyboard Input Not Working
- Verify `BevyInputManager` listeners are attached
- Check key code mapping in `convertKeyEvent()`
- Ensure runtime is initialized before injecting input

## Critical Development Notes

### Window Transparency ⭐ CRITICAL

**Issue**: Bevy renders to the back layer of the Tauri window, while the frontend HTML/CSS renders to the front layer. If the frontend has a background color, it will completely block the Bevy rendering.

**Requirements**:
1. **Tauri window must be transparent**:
   ```json
   // src-tauri/tauri.conf.json
   {
     "app": {
       "windows": [{
         "transparent": true  // ← REQUIRED
       }]
     }
   }
   ```

2. **Global CSS must be transparent**:
   ```css
   /* src/style.css */
   :root {
     background-color: transparent;
   }

   html, body, #app {
     background: transparent;
   }
   ```

3. **Component-level styles must be transparent**:
   ```svelte
   <style>
     :global(body) {
       background: transparent;
     }
     :global(html) {
       background: transparent;
     }
   </style>
   ```

4. **Viewport elements must be transparent**:
   ```svelte
   <div class="bevy-viewport" style="background: transparent;"></div>
   ```

**Why**: Bevy renders on a separate layer behind the webview. If the webview has any background color, it will occlude the Bevy rendering.

**Testing**:
- Use browser DevTools to verify `background: transparent` on all relevant elements
- Check that `html` and `body` have transparent computed styles
- Verify that viewport container elements are transparent

**Common mistakes**:
- Forgetting to set `:global(body)` background to transparent in Svelte
- Setting background colors on container elements
- Using `background-color` instead of `background` shorthand
- Not checking inherited background colors from parent elements

---

### Window Size Synchronization

**Issue**: Bevy's rendering surface must match the Tauri window size for correct rendering.

**Requirements**:
1. **Initial sync**: When replacing window handle in `replace_window_handle`, sync the window resolution:
   ```rust
   window.resolution = WindowResolution::new(tauri_size.width, tauri_size.height);
   ```

2. **Resize events**: Use Tauri's `onResized()` listener, NOT the browser's `window.resize` event:
   ```typescript
   // CORRECT - Use Tauri's window API
   const tauriWindow = getCurrentWindow();
   await tauriWindow.onResized(async () => {
       await syncWindowSize();
       this.updateAllViewports();
   });

   // WRONG - Browser's resize event doesn't fire in Tauri
   window.addEventListener('resize', () => { /* won't trigger */ });
   ```

**Why**: In Tauri, the webview's `window.resize` event does not fire when the user drags the window edges. Only Tauri's native window events fire.

---

### Viewport Clipping ⭐ CRITICAL

**Issue**: When a Tauri window shrinks and a DOM element (viewport) is partially outside the window bounds, the content must be **clipped** (truncated) rather than scaled. The 3D scene should render at its original size, with only the visible portion displayed.

**Problem Symptoms**:
- Content appears scaled/shrunk when viewport element is partially outside window
- Mouse clicks don't align with rendered objects
- Objects appear "squashed" instead of simply cropped

**Solution Architecture**:

The plugin uses Bevy's `sub_camera_view` feature to handle clipping:

```
┌─────────────────────────────────────────────────────────────┐
│                    Original Element Size                    │
│  (original_width x original_height)                         │
│                                                             │
│  ┌──────────────────────────────────────┐                  │
│  │         Full Scene Rendered          │                  │
│  │         at Original Size             │                  │
│  │                                      │                  │
│  │    ┌──────────────────┐              │                  │
│  │    │  Visible Area    │◄─── sub_camera_view.offset     │
│  │    │  (width x height)│              │                  │
│  │    │                  │              │                  │
│  │    └──────────────────┘              │                  │
│  │         ▲                            │                  │
│  └─────────┴────────────────────────────┘                  │
│            │                                                 │
│            └─► Only visible portion displayed on screen     │
└─────────────────────────────────────────────────────────────┘
```

**Frontend Clipping Calculation** ([`guest-js/index.ts`](guest-js/index.ts)):

```typescript
// Calculate visible bounds (clipped to window edges)
const visibleLeft = Math.max(0, rect.left);
const visibleTop = Math.max(0, rect.top);
const visibleRight = Math.min(windowWidth, rect.right);
const visibleBottom = Math.min(windowHeight, rect.bottom);

const visibleWidth = visibleRight - visibleLeft;
const visibleHeight = visibleBottom - visibleTop;

// Calculate clipping offsets (how much is clipped from left/top)
const clipOffsetX = Math.max(0, -rect.left) / rect.width;
const clipOffsetY = Math.max(0, -rect.top) / rect.height;

// Send config with clipping information
const config: ViewportConfig = {
    id,
    x: visibleLeft / windowWidth,
    y: visibleTop / windowHeight,
    width: visibleWidth / windowWidth,
    height: visibleHeight / windowHeight,
    originalWidth: rect.width / windowWidth,      // Full element size
    originalHeight: rect.height / windowHeight,
    clipOffsetX,    // Portion clipped from left
    clipOffsetY,    // Portion clipped from top
};
```

**Backend Clipping Implementation** ([`src/viewport.rs`](src/viewport.rs)):

```rust
// ViewportData stores both visible and original dimensions
pub struct ViewportData {
    pub x: f32,           // Visible area position (normalized)
    pub y: f32,
    pub width: f32,       // Visible area size
    pub height: f32,
    pub original_width: f32,   // Original element size
    pub original_height: f32,
    pub clip_offset_x: f32,    // How much clipped from left
    pub clip_offset_y: f32,    // How much clipped from top
}

// In update_viewport system:
if clip_data.is_clipped() {
    camera.sub_camera_view = Some(bevy::camera::SubCameraView {
        // Render the full scene at original element size
        full_size: UVec2::new(
            (clip_data.original_width * window_size.x as f32) as u32,
            (clip_data.original_height * window_size.y as f32) as u32,
        ),
        // Starting position within the full render (the clipped portion)
        offset: Vec2::new(
            clip_data.clip_offset_x * original_width_pixels,
            clip_data.clip_offset_y * original_height_pixels,
        ),
        // Display size (visible area only)
        size: UVec2::new(visible_width_pixels, visible_height_pixels),
    });
}
```

**Mouse Coordinate Handling**:

When a viewport is clipped, mouse coordinates are calculated relative to the **visible area**:

```typescript
// Frontend: Calculate mouse position relative to VISIBLE area
const visibleRect = {
    left: Math.max(0, rect.left),
    top: Math.max(0, rect.top),
    width: Math.min(windowWidth, rect.right) - Math.max(0, rect.left),
    height: Math.min(windowHeight, rect.bottom) - Math.max(0, rect.top),
};

const x = (event.clientX - visibleRect.left) / visibleRect.width;
const y = (event.clientY - visibleRect.top) / visibleRect.height;
```

**Key Implementation Files**:

| File | Purpose |
|------|---------|
| [`src/models.rs`](src/models.rs) | `ViewportConfig` with optional clipping fields |
| [`src/bevy/viewport.rs`](src/bevy/viewport.rs) | `ViewportData`, `ViewportClipData`, `sub_camera_view` logic |
| [`src/commands.rs`](src/commands.rs) | `set_viewport` with clipping support |
| [`guest-js/index.ts`](guest-js/index.ts) | Clipping calculation in `calculateViewportConfig` |

**Testing Clipping**:

1. Shrink the Tauri window so a viewport element is partially outside
2. Verify the 3D content is NOT scaled/squashed
3. Verify only the visible portion is displayed (cropped, not scaled)
4. Test mouse clicks align correctly with visible objects

**Common Mistakes**:
- Using viewport-relative coordinates without considering clipping offsets
- Scaling the render instead of using `sub_camera_view`
- Calculating mouse coordinates relative to the full element instead of visible area

### Coordinate Systems

| Context | API | Unit |
|---------|-----|------|
| Tauri `innerSize()` | `window.innerSize()` | Physical pixels |
| Bevy `WindowResolution::new()` | `WindowResolution::new(w, h)` | Physical pixels (u32) |
| Viewport registry | Normalized coordinates | 0-1 range |
| Camera viewport | `Viewport::physical_position/size` | Physical pixels |

**Key point**: Tauri's `innerSize()` returns physical pixels directly, no conversion needed when passing to Bevy's `WindowResolution::new()`.

### Thread Safety

- `BevyRuntime` is marked `Send + Sync` but the Bevy `App` is NOT thread-safe
- All access to `BevyRuntime` must occur on the main thread
- Use `app.run_on_main_thread()` for cross-thread calls from async commands

### Command Permissions

**CRITICAL**: When adding new Tauri commands, you must update permissions in multiple locations. If you forget, the command will fail with "not allowed" or "Command not found".

**Required Steps** (must complete ALL 4):

1. **Add command to `src/commands.rs`** with `#[command]` attribute:
   ```rust
   #[command]
   pub(crate) async fn my_new_command<R: Runtime>(app: AppHandle<R>) -> Result<()> {
       // implementation
   }
   ```

2. **Register in `src/lib.rs`** `invoke_handler!` macro:
   ```rust
   .invoke_handler(tauri::generate_handler![
       commands::update_frame,
       commands::my_new_command,  // <-- Add here
       // ... other commands
   ])
   ```

3. **Add to `build.rs` COMMANDS array**:
   ```rust
   const COMMANDS: &[&str] = &[
       "update_frame",
       "my_new_command",  // <-- Add here (snake_case)
       // ...
   ];
   ```

4. **Add permission to `permissions/default.toml`**:
   ```toml
   permissions = [
       "allow-update-frame",
       "allow-my-new-command",  # <-- Add here (snake_case with allow- prefix)
       # ...
   ]

   [allow-my-new-command]
   description = "Allows doing X, Y, Z"
   ```

**Error messages if incomplete**:
- Missing in permissions: `"bevy.my_new_command not allowed"`
- Missing in build.rs or invoke_handler: `"Command not found"`
- Schema mismatch: Run `pnpm install` in example app to regenerate schemas

**After modifying permissions**:
```bash
cd examples/tauri-app
pnpm install  # Regenerates schemas from permissions
pnpm tauri dev
```

### Debugging

- Check terminal output for debug messages when running dev mode
- Use browser DevTools Console for frontend logging
- Verify viewport IDs match between frontend and Bevy camera components
- Check that cameras have both `EditorCamera` and `ViewportId` components

## Performance Optimization ⭐ NEW

### Batch Updates

The `setViewportsBatch` command updates multiple viewports in a single IPC call:

**TypeScript:**
```typescript
await setViewportsBatch([
  { id: 'v1', x: 0, y: 0, width: 0.5, height: 1 },
  { id: 'v2', x: 0.5, y: 0, width: 0.5, height: 1 }
])
```

**Performance Benefits:**
- Single IPC round-trip instead of N
- Reduced serialization overhead
- Better cache locality in Rust

### Viewport Update Threshold

`BevyViewportManager` supports change detection to avoid unnecessary updates:

```typescript
const manager = new BevyViewportManager({
  updateThreshold: 0.001  // Only update if change > 0.1%
})
```

**Recommended Thresholds:**
- `0.001` (0.1%) - Default, good for smooth animations
- `0.005` (0.5%) - Better performance, acceptable for most apps
- `0.01` (1%) - Maximum performance, may skip small adjustments

### Frame Loop Optimization

The frame loop includes error recovery to prevent infinite error loops:

```typescript
// From guest-js/index.ts
const MAX_CONSECUTIVE_ERRORS = 10;

if (consecutiveErrors >= MAX_CONSECUTIVE_ERRORS) {
  console.error('Too many consecutive errors, stopping frame loop');
  return;
}
```

**Best Practices:**
- Always handle errors in frame updates
- Use error boundaries in React/Svelte
- Monitor frame rate in production builds

### Memory Management

**Resource Cleanup:**
```typescript
// Always clean up on component unmount
onUnmount(() => {
  bevy.viewports.destroy()
  bevy.input.detachKeyboardListeners()
})
```

**Viewport Lifecycle:**
- Unregister unused viewports
- Remove camera entities when viewport is removed
- Clear event listeners on destroy

### Profiling

**Enable Bevy Diagnostics:**
```rust
// In bevy_runtime.rs
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::diagnostic::EntityCountDiagnosticsPlugin;

app.add_plugins(FrameTimeDiagnosticsPlugin::default());
app.add_plugins(EntityCountDiagnosticsPlugin::default());
```

**Measure Frame Time:**
```bash
# Run with frame time diagnostics
RUST_LOG=bevy::diagnostic=info pnpm tauri dev
```

### Common Performance Pitfalls

❌ **Don't:**
```typescript
// Bad - Multiple IPC calls
for (const viewport of viewports) {
  await setViewport(viewport.config)
}

// Bad - Updating every frame on every scroll event
window.addEventListener('scroll', () => {
  await setViewport(config)  // No throttling
})
```

✅ **Do:**
```typescript
// Good - Batch update
await setViewportsBatch(viewports.map(v => v.config))

// Good - Throttled updates
manager.scheduleUpdate()  // BevyViewportManager handles throttling
```

## Testing

See [TESTING.md](TESTING.md) for comprehensive testing documentation.

### Quick Test Checklist

- [ ] Plugin compiles without errors (`cargo check`)
- [ ] TypeScript API builds (`pnpm build`)
- [ ] Example app runs (`pnpm tauri dev`)
- [ ] Viewports render correctly
- [ ] Window resize works
- [ ] Keyboard input works
- [ ] No memory leaks (check with Valgrind on Linux)

## See Also

- **[USER_MANUAL.md](USER_MANUAL.md)** - Comprehensive user guide with examples ⭐ NEW
- [TESTING.md](TESTING.md) - Testing guide
- [FIXES.md](FIXES.md) - Detailed documentation of window size sync fix
- [Bevy Engine Docs](https://bevyengine.org/learn/) - Official Bevy documentation
- [Tauri Docs](https://tauri.app/v1/guides/) - Official Tauri documentation
