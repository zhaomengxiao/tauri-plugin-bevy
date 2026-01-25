# Tauri Development Reference

Detailed reference for Tauri configuration options, APIs, and advanced features.

## Configuration Reference

### tauri.conf.json Structure

#### Top-Level Properties

- **productName** (string): Application name
- **version** (string): App version (semver or path to package.json)
- **identifier** (string, required): Reverse domain notation (e.g., `com.example.app`)
- **mainBinaryName** (string|null): Override main binary filename

#### build Configuration

```json
{
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build",
    "beforeBundleCommand": "npm run bundle",
    "devUrl": "http://localhost:5173",
    "frontendDist": "../dist",
    "additionalWatchFolders": [],
    "features": [],
    "removeUnusedCommands": false,
    "runner": null
  }
}
```

- **beforeDevCommand**: Command to run before `tauri dev`
- **beforeBuildCommand**: Command to run before `tauri build`
- **beforeBundleCommand**: Command to run before bundling phase
- **devUrl**: Development server URL
- **frontendDist**: Path to frontend dist directory or array of files
- **additionalWatchFolders**: Additional paths to watch for changes
- **features**: Cargo features to enable
- **removeUnusedCommands**: Remove unused commands during build
- **runner**: Custom binary runner configuration

#### app Configuration

```json
{
  "app": {
    "enableGTKAppId": false,
    "macOSPrivateApi": false,
    "security": {
      "assetProtocol": {
        "enable": false,
        "scope": []
      },
      "capabilities": [],
      "csp": null,
      "devCsp": null,
      "dangerousDisableAssetCspModification": false,
      "freezePrototype": false,
      "headers": null,
      "pattern": {
        "use": "brownfield"
      }
    },
    "trayIcon": null,
    "windows": [],
    "withGlobalTauri": false
  }
}
```

##### Security Configuration

- **assetProtocol**: Custom protocol configuration
  - **enable**: Enable custom asset protocol
  - **scope**: File system access scope (glob patterns)

- **capabilities**: List of capability identifiers or inline capabilities

- **csp**: Content Security Policy for production builds

- **devCsp**: Content Security Policy for development

- **dangerousDisableAssetCspModification**: Disable Tauri CSP injection (boolean or array of directives)

- **freezePrototype**: Freeze Object.prototype when using custom protocol

- **headers**: HTTP headers to add to responses

- **pattern**: Application pattern
  - **brownfield**: Standard pattern
  - **isolation**: Isolation pattern with secure directory

##### Window Configuration

```json
{
  "windows": [
    {
      "label": "main",
      "title": "My App",
      "url": "index.html",
      "width": 800,
      "height": 600,
      "minWidth": 400,
      "minHeight": 300,
      "maxWidth": null,
      "maxHeight": null,
      "resizable": true,
      "fullscreen": false,
      "maximized": false,
      "visible": true,
      "decorations": true,
      "alwaysOnTop": false,
      "alwaysOnBottom": false,
      "skipTaskbar": false,
      "transparent": false,
      "focused": true,
      "closable": true,
      "minimizable": true,
      "maximizable": true,
      "center": false,
      "x": null,
      "y": null,
      "theme": null,
      "titleBarStyle": "Visible",
      "backgroundColor": null,
      "devtools": true
    }
  ]
}
```

#### bundle Configuration

```json
{
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [],
    "identifier": null,
    "resources": [],
    "externalBin": [],
    "copyright": null,
    "category": null,
    "shortDescription": null,
    "longDescription": null,
    "windows": {
      "certificateThumbprint": null,
      "digestAlgorithm": null,
      "timestampUrl": null,
      "tsp": false,
      "webviewInstallMode": {
        "type": "downloadBootstrapper",
        "silent": true
      },
      "allowDowngrades": true,
      "nsis": null,
      "wix": null
    },
    "macOS": {
      "frameworks": [],
      "minimumSystemVersion": "10.13",
      "exceptionDomain": null,
      "signingIdentity": null,
      "providerShortName": null,
      "entitlements": null,
      "infoPlist": null,
      "hardenedRuntime": true
    },
    "linux": {
      "deb": {
        "depends": [],
        "files": {}
      },
      "appimage": {
        "bundleMediaFramework": false,
        "files": {}
      },
      "rpm": {
        "epoch": 0,
        "release": "1",
        "depends": [],
        "files": {}
      }
    },
    "android": {
      "minSdkVersion": 24,
      "versionCode": null,
      "autoIncrementVersionCode": false
    },
    "iOS": {
      "minimumSystemVersion": "14.0",
      "bundleVersion": null,
      "developmentTeam": null,
      "infoPlist": null,
      "frameworks": [],
      "template": null
    }
  }
}
```

#### plugins Configuration

```json
{
  "plugins": {
    "plugin-name": {
      "configKey": "configValue"
    }
  }
}
```

## Command API Reference

### Command Attributes

- `#[tauri::command]`: Mark function as a command
- `#[tauri::command(rename_all = "snake_case")]`: Rename arguments
- `#[tauri::command(async)]`: Force async execution

### Command Parameters

Commands can accept:
- Primitive types: `String`, `i32`, `bool`, etc.
- Collections: `Vec<T>`, `HashMap<K, V>`
- Custom types implementing `serde::Deserialize`
- Special types:
  - `AppHandle<R>`: Application handle
  - `WebviewWindow<R>`: Window instance
  - `tauri::State<'_, T>`: Managed state
  - `tauri::ipc::Channel<T>`: Streaming channel
  - `tauri::ipc::Request`: Raw request object

### Command Return Types

Commands can return:
- Any type implementing `serde::Serialize`
- `Result<T, E>` where `E` implements `serde::Serialize`
- `tauri::ipc::Response` for binary data

## Event API Reference

### Frontend Event API

```typescript
// Emit global event
emit(eventName: string, payload?: unknown): Promise<void>

// Emit to specific webview
emitTo(webviewLabel: string, eventName: string, payload?: unknown): Promise<void>

// Listen to event
listen<T>(eventName: string, handler: (event: Event<T>) => void): Promise<UnlistenFn>

// Listen once
once<T>(eventName: string, handler: (event: Event<T>) => void): Promise<UnlistenFn>
```

### Rust Event API

```rust
// Emit global event
app.emit(event: &str, payload: impl Serialize) -> Result<()>

// Emit to webview
app.emit_to(label: &str, event: &str, payload: impl Serialize) -> Result<()>

// Listen to event
app.listen(event: &str, handler: impl Fn(Event) + Send + 'static) -> EventId

// Listen once
app.once(event: &str, handler: impl Fn(Event) + Send + 'static) -> EventId
```

## Channel API Reference

### Frontend Channel API

```typescript
import { Channel } from '@tauri-apps/api/core';

const channel = new Channel<T>();

channel.onmessage = (message: T) => {
  // Handle message
};

channel.onerror = (error: Error) => {
  // Handle error
};
```

### Rust Channel API

```rust
use tauri::ipc::Channel;

#[tauri::command]
async fn stream_data(channel: Channel<&[u8]>) -> Result<(), String> {
    channel.send(&data).map_err(|e| e.to_string())?;
    Ok(())
}
```

## Capability Reference

### Capability Structure

```json
{
  "identifier": "capability-name",
  "description": "Description of capability",
  "windows": ["main", "settings"],
  "webviews": ["webview-1"],
  "platforms": ["macOS", "windows", "linux"],
  "permissions": [
    "core:default",
    "core:window:allow-close",
    {
      "identifier": "fs:allow-read-file",
      "allow": [
        {
          "path": "$HOME/**"
        }
      ]
    }
  ],
  "local": true,
  "remote": {
    "urls": ["https://*.example.com"]
  }
}
```

### Permission Format

```json
{
  "identifier": "permission-name",
  "description": "Permission description",
  "commands": {
    "allow": ["command1", "command2"],
    "deny": ["command3"]
  },
  "scope": {
    "allow": [
      {
        "path": "$HOME/**"
      }
    ],
    "deny": [
      {
        "path": "$HOME/.ssh/**"
      }
    ]
  }
}
```

### Permission Set Format

```json
{
  "identifier": "permission-set-name",
  "description": "Set description",
  "permissions": [
    "permission1",
    "permission2"
  ]
}
```

## Window API Reference

### Creating Windows

```rust
use tauri::{Manager, WindowUrl};

tauri::WindowBuilder::new(
    &app,
    "label",
    WindowUrl::App("index.html".into())
)
.title("Window Title")
.inner_size(800.0, 600.0)
.resizable(true)
.build()?;
```

### Window Methods

```rust
// Show/hide
window.show()?;
window.hide()?;

// Focus
window.set_focus(true)?;

// Minimize/maximize
window.minimize()?;
window.maximize()?;
window.unmaximize()?;

// Close
window.close()?;

// Position and size
window.set_position(LogicalPosition::new(100.0, 100.0))?;
window.set_size(LogicalSize::new(800.0, 600.0))?;

// Title
window.set_title("New Title")?;

// Always on top
window.set_always_on_top(true)?;

// Fullscreen
window.set_fullscreen(true)?;
```

### Frontend Window API

```typescript
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';

const window = getCurrentWebviewWindow();

// Window properties
window.label;
window.url;

// Window methods
await window.close();
await window.hide();
await window.show();
await window.minimize();
await window.maximize();
await window.unmaximize();
await window.setFocus();
await window.setFullscreen(true);
await window.setTitle('New Title');
```

## Path API Reference

### Rust Path API

```rust
use tauri::api::path;

// App directories
let app_dir = path::app_dir(&app.config())?;
let app_data_dir = path::app_data_dir(&app.config())?;
let app_local_data_dir = path::app_local_data_dir(&app.config())?;
let app_cache_dir = path::app_cache_dir(&app.config())?;
let app_log_dir = path::app_log_dir(&app.config())?;

// User directories
let home_dir = path::home_dir()?;
let desktop_dir = path::desktop_dir()?;
let document_dir = path::document_dir()?;
let download_dir = path::download_dir()?;
let audio_dir = path::audio_dir()?;
let video_dir = path::video_dir()?;
let picture_dir = path::picture_dir()?;
let public_dir = path::public_dir()?;
let temp_dir = path::temp_dir()?;
let resource_dir = path::resource_dir(&app.config())?;
```

### Frontend Path API

```typescript
import { appDataDir, homeDir, documentDir } from '@tauri-apps/api/path';

const appData = await appDataDir();
const home = await homeDir();
const documents = await documentDir();
```

## File System API Reference

### Rust File System

```rust
use tauri::api::fs;

// Read file
let content = fs::read_file("path/to/file")?;

// Write file
fs::write_file("path/to/file", content)?;

// Read directory
let entries = fs::read_dir("path/to/dir")?;

// Create directory
fs::create_dir("path/to/dir", true)?; // recursive

// Remove file/directory
fs::remove_file("path/to/file")?;
fs::remove_dir("path/to/dir", true)?; // recursive
```

### Frontend File System API

```typescript
import { readTextFile, writeTextFile, readDir } from '@tauri-apps/api/fs';

// Read file
const content = await readTextFile('path/to/file');

// Write file
await writeTextFile('path/to/file', content);

// Read directory
const entries = await readDir('path/to/dir');
```

## Dialog API Reference

### Frontend Dialog API

```typescript
import { open, save } from '@tauri-apps/api/dialog';

// Open file dialog
const file = await open({
  multiple: false,
  filters: [{
    name: 'Images',
    extensions: ['png', 'jpg']
  }]
});

// Save file dialog
const path = await save({
  filters: [{
    name: 'Text',
    extensions: ['txt']
  }]
});
```

## Process API Reference

### Rust Process API

```rust
use tauri::api::process::{Command, CommandEvent};

let (mut rx, child) = Command::new("echo")
    .args(&["hello"])
    .spawn()?;

while let Some(event) = rx.recv().await {
    match event {
        CommandEvent::Stdout(line) => println!("stdout: {}", line),
        CommandEvent::Stderr(line) => println!("stderr: {}", line),
        CommandEvent::Error(error) => eprintln!("error: {}", error),
        CommandEvent::Terminated(payload) => {
            println!("terminated: {:?}", payload);
            break;
        }
    }
}
```

## HTTP API Reference

### Frontend HTTP API

```typescript
import { fetch } from '@tauri-apps/api/http';

const response = await fetch('https://api.example.com/data', {
  method: 'GET',
  headers: {
    'Content-Type': 'application/json'
  }
});

const data = await response.json();
```

## Notification API Reference

### Frontend Notification API

```typescript
import { sendNotification } from '@tauri-apps/api/notification';

await sendNotification({
  title: 'Hello',
  body: 'This is a notification'
});
```

## Global Shortcut API Reference

### Rust Global Shortcut

```rust
use tauri::{GlobalShortcutManager, Manager};

app.global_shortcut_manager()
    .register("Ctrl+Shift+A", move || {
        println!("Shortcut pressed!");
    })?;
```

### Frontend Global Shortcut

```typescript
import { register, unregister } from '@tauri-apps/api/globalShortcut';

await register('CommandOrControl+Shift+A', () => {
  console.log('Shortcut pressed');
});
```

## Store API Reference

### Frontend Store API

```typescript
import { Store } from '@tauri-apps/api/store';

const store = new Store('.settings.dat');

// Set value
await store.set('key', 'value');

// Get value
const value = await store.get('key');

// Delete value
await store.delete('key');

// Save
await store.save();
```

## System Tray API Reference

### Rust System Tray

```rust
use tauri::{SystemTray, SystemTrayMenu, SystemTrayMenuItem};

let tray_menu = SystemTrayMenu::new()
    .add_item(SystemTrayMenuItem::new("Show", "show"))
    .add_item(SystemTrayMenuItem::new("Quit", "quit"));

let system_tray = SystemTray::new()
    .with_menu(tray_menu);

tauri::Builder::default()
    .system_tray(system_tray)
    .on_system_tray_event(|app, event| {
        match event {
            SystemTrayEvent::MenuItemClick { id, .. } => {
                match id.as_str() {
                    "quit" => app.exit(0),
                    _ => {}
                }
            }
            _ => {}
        }
    })
    .run(tauri::generate_context!())?;
```

## Updater API Reference

### Frontend Updater API

```typescript
import { check } from '@tauri-apps/api/updater';

const update = await check();

if (update?.available) {
  await update.downloadAndInstall();
}
```

## Mobile-Specific APIs

### Android

- Use Kotlin/Java for native code
- Access Android SDK through Tauri plugin system
- Use `@app.tauri.annotation.Command` for commands

### iOS

- Use Swift for native code
- Access iOS SDK through Tauri plugin system
- Use `@objc` functions for commands

## Environment Variables

Tauri sets these environment variables during build:

- `TAURI_ENV_PLATFORM`: Platform (windows, macos, linux, android, ios)
- `TAURI_ENV_ARCH`: Architecture (x86_64, aarch64, etc.)
- `TAURI_ENV_FAMILY`: Platform family (windows, unix)
- `TAURI_ENV_PLATFORM_VERSION`: OS version
- `TAURI_ENV_PLATFORM_TYPE`: Platform type (desktop, mobile)
- `TAURI_ENV_DEBUG`: Debug mode (true/false)

## Build Scripts

### build.rs Example

```rust
fn main() {
    tauri_build::build()
}
```

### Plugin build.rs Example

```rust
const COMMANDS: &[&str] = &["command1", "command2"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
```

## Common Error Types

### Custom Error with thiserror

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Custom error: {0}")]
    Custom(String),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}
```

## Performance Tips

1. **Use async commands** for I/O operations
2. **Use channels** for streaming large data
3. **Use events** for notifications (not for large payloads)
4. **Minimize serialization** - use binary formats when possible
5. **Cache state** in Rust when possible
6. **Batch operations** when dealing with multiple files
7. **Use streaming** for large file operations

## Security Best Practices

1. **Principle of least privilege**: Only grant necessary permissions
2. **Use capabilities**: Organize permissions by window/feature
3. **Validate inputs**: Always validate command arguments
4. **Use scopes**: Restrict file system access with scopes
5. **CSP configuration**: Configure Content Security Policy properly
6. **Avoid eval**: Never use `eval()` in frontend code
7. **Sanitize paths**: Validate and sanitize file paths
8. **Error messages**: Don't expose sensitive information in errors

## Troubleshooting

### Common Issues

1. **Command not found**: Check capability permissions
2. **Serialization errors**: Ensure types implement Serialize/Deserialize
3. **Async borrowing errors**: Use owned types or wrap in Result
4. **Build errors**: Check Cargo.toml dependencies
5. **Permission denied**: Verify capability configuration
6. **Window not showing**: Check window configuration and visibility

### Debug Tips

1. Enable devtools in development
2. Check browser console for frontend errors
3. Check terminal for Rust errors
4. Use `tauri dev --verbose` for detailed logs
5. Check `tauri.conf.json` syntax
6. Verify capability files are valid JSON
