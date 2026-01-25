# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Tauri Plugin bevy is a cross-platform Tauri 2.x plugin that integrates Bevy game engine functionality with Tauri applications. The plugin enables **multi-viewport rendering**, where Bevy 3D content can be rendered to multiple DOM elements within a single Tauri window.

### Key Features

- **Multi-viewport rendering**: Render Bevy content to multiple canvas/div elements in the frontend
- **External frame control**: Bevy's update loop is controlled externally by the plugin
- **Tauri window integration**: Uses the existing Tauri window rather than creating a new Bevy window
- **Keyboard input forwarding**: Forward keyboard events from frontend to Bevy
- **Normalized coordinates**: Viewport positions use 0-1 normalized coordinates for DPI independence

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

The plugin follows Tauri's standard plugin architecture:

| File | Purpose |
|------|---------|
| `src/lib.rs` | Plugin entry point, `BevyExt` trait, command registration |
| `src/commands.rs` | Tauri command handlers (async functions invoked from frontend) |
| `src/desktop.rs` | Desktop implementation with `Bevy<R>` struct and `BevyFrameTicker` |
| `src/mobile.rs` | Mobile-specific implementation stub |
| `src/bevy_runtime.rs` | Core `BevyRuntime` struct wrapping Bevy `App` |
| `src/viewport.rs` | Multi-viewport system (`ViewportRegistry`, `ViewportData`, `update_viewport` system) |
| `src/window.rs` | Window handle bridging between Tauri and Bevy |
| `src/models.rs` | Serde request/response models |
| `src/error.rs` | Error types (`Error::Bevy`, `Error::BevyNotReady`, etc.) |

### Key Types and Methods

#### `Bevy<R>` (Desktop Implementation)

Located in `src/desktop.rs`, this is the main plugin state managed by Tauri.

```rust
pub struct Bevy<R: Runtime> {
    app: AppHandle<R>,
    runtime: Arc<Mutex<Option<BevyRuntime>>>,  // Interior mutability
    viewport_registry: SharedViewportRegistry,
    options: BevyPluginOptions,
    bevy_ready: Arc<Mutex<bool>>,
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

Located in `src/bevy_runtime.rs`, wraps a Bevy `App` with external frame control.

```rust
pub struct BevyRuntime {
    app: App,
    frame_count: u64,
}
```

**Key Methods:**
- `new<R: Runtime>(window: WebviewWindow<R>, viewport_registry: Arc<Mutex<ViewportRegistry>>) -> Self` - Create with default scene
- `update_without_sleep(&mut self)` - Update Bevy without internal sleep
- `handle_window_event(&mut self, event: tauri::WindowEvent)` - Handle window resize/DPI changes
- `inject_keyboard_input(&mut self, key: &str, pressed: bool)` - Inject keyboard input into Bevy

**Safety:** `BevyRuntime` is marked `Send + Sync` but the actual Bevy `App` is not thread-safe. All access must occur on the main thread.

#### `ViewportRegistry` and Multi-Viewport System

Located in `src/viewport.rs`.

```rust
#[derive(Resource, Default)]
pub struct ViewportRegistry {
    pub viewports: HashMap<String, Arc<Mutex<ViewportData>>>,
}

#[derive(Debug, Clone, Default)]
pub struct ViewportData {
    pub x: f32, pub y: f32, pub width: f32, pub height: f32,  // Normalized 0-1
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

### Initialization Flow

1. Plugin is registered in Tauri app with `init()` or `init_with_options()`
2. Frontend calls `initBevy()` command
3. `init_bevy` command gets the main window and calls `app.bevy().init_runtime(window)`
4. `init_runtime_internal` creates `BevyRuntime::new()`
5. Bevy app is built with plugins, systems, and default scene
6. `app.finish()` and `app.cleanup()` complete initialization
7. `bevy-ready` event is emitted
8. Frontend can now register viewports and control rendering

### Guest API (TypeScript)

The `guest-js/index.ts` file provides the frontend API:

**Low-Level Commands:**
- `isBevyReady()` - Query if Bevy is initialized
- `initBevy()` - Initialize Bevy runtime
- `setViewport(config)` - Update viewport configuration
- `injectKeyboard(input)` - Inject keyboard input
- `getViewportCount()` - Get viewport count
- `listViewports()` - List viewport IDs
- `removeViewport(id)` - Remove a viewport

**High-Level API:**
- `BevyViewportManager` - Auto-tracking viewport manager with ResizeObserver
- `BevyInputManager` - Keyboard event listener manager
- `createBevyIntegration()` - Factory function that creates both managers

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

### See Also

- [FIXES.md](FIXES.md) - Detailed documentation of window size sync fix
