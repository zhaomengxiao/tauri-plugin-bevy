---
name: tauri-development
description: Comprehensive guide for developing Tauri applications including project structure, configuration, frontend-backend communication, security, and plugin development. Use when working with Tauri projects, creating Tauri apps, configuring tauri.conf.json, implementing commands/events, developing plugins, or handling security permissions.
---

# Tauri Development Guide

Complete guide for building Tauri applications with Rust backend and web frontend.

## Project Structure

A Tauri project consists of two main parts:

```
.
├── package.json          # Frontend package configuration
├── index.html           # Frontend entry point
├── src/                 # Frontend source code
│   └── main.js
└── src-tauri/           # Rust backend project
    ├── Cargo.toml       # Rust dependencies
    ├── Cargo.lock       # Dependency lock file
    ├── build.rs         # Build script with tauri_build::build()
    ├── tauri.conf.json  # Main Tauri configuration
    ├── src/
    │   ├── main.rs      # Desktop entry point (don't modify)
    │   └── lib.rs       # Main application logic
    ├── icons/           # App icons (output of `tauri icon`)
    └── capabilities/    # Security capability files
        └── default.json
```

### Key Files

**tauri.conf.json**: Main configuration file containing app settings, build config, window config, and security settings.

**src-tauri/src/lib.rs**: Contains the main application logic. Use `#[cfg_attr(mobile, tauri::mobile_entry_point)]` for mobile support. Define commands here or in separate modules.

**src-tauri/src/main.rs**: Desktop entry point. Usually just calls `app_lib::run()`. Don't modify this file.

**build.rs**: Must contain `tauri_build::build()` for Tauri's build system.

**capabilities/**: Directory for security capability files that define which commands windows can access.

## Configuration

### Basic tauri.conf.json Structure

```json
{
  "productName": "my-app",
  "version": "0.1.0",
  "identifier": "com.example.myapp",
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build",
    "devUrl": "http://localhost:5173",
    "frontendDist": "../dist"
  },
  "app": {
    "security": {
      "csp": null,
      "capabilities": []
    },
    "windows": [
      {
        "label": "main",
        "title": "My App",
        "width": 800,
        "height": 600
      }
    ]
  },
  "bundle": {},
  "plugins": {}
}
```

### Frontend Build Configuration (Vite Example)

**vite.config.js**:
```javascript
import { defineConfig } from 'vite';

const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    host: host || false,
    hmr: host ? {
      protocol: 'ws',
      host,
      port: 1421,
    } : undefined,
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  envPrefix: ['VITE_', 'TAURI_ENV_*'],
  build: {
    target: process.env.TAURI_ENV_PLATFORM == 'windows'
      ? 'chrome105'
      : 'safari13',
    minify: !process.env.TAURI_ENV_DEBUG ? 'esbuild' : false,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
});
```

**tauri.conf.json build section**:
```json
{
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build",
    "devUrl": "http://localhost:5173",
    "frontendDist": "../dist"
  }
}
```

## Frontend-Backend Communication

### Commands (Type-Safe Function Calls)

Commands are the primary way to call Rust functions from JavaScript.

#### Defining Commands in lib.rs

```rust
#[tauri::command]
fn my_command(message: String) -> String {
    format!("Received: {}", message)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![my_command])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

#### Commands in Separate Modules

**src-tauri/src/commands.rs**:
```rust
#[tauri::command]
pub fn my_command(message: String) -> String {
    format!("Received: {}", message)
}
```

**src-tauri/src/lib.rs**:
```rust
mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::my_command])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**Note**: Commands in `lib.rs` cannot be `pub` due to glue code generation limitations. Commands in separate modules must be `pub`.

#### Calling Commands from JavaScript

```javascript
import { invoke } from '@tauri-apps/api/core';

// Simple call
const result = await invoke('my_command', { message: 'Hello' });

// With error handling
try {
  const result = await invoke('my_command', { message: 'Hello' });
  console.log(result);
} catch (error) {
  console.error('Command failed:', error);
}
```

#### Command Arguments

Arguments use camelCase in JavaScript by default. Use `rename_all` attribute for snake_case:

```rust
#[tauri::command(rename_all = "snake_case")]
fn my_command(invoke_message: String) -> String {
    invoke_message
}
```

```javascript
await invoke('my_command', { invoke_message: 'Hello' });
```

#### Returning Data

Commands can return any type that implements `serde::Serialize`:

```rust
#[derive(serde::Serialize)]
struct Response {
    message: String,
    count: usize,
}

#[tauri::command]
fn get_data() -> Response {
    Response {
        message: "Success".into(),
        count: 42,
    }
}
```

For large data (files, binary), use `tauri::ipc::Response`:

```rust
use tauri::ipc::Response;

#[tauri::command]
fn read_file() -> Response {
    let data = std::fs::read("/path/to/file").unwrap();
    Response::new(data)
}
```

#### Error Handling

Commands return `Result<T, E>` where `E` must implement `serde::Serialize`:

```rust
#[tauri::command]
fn login(user: String, password: String) -> Result<String, String> {
    if user == "admin" && password == "secret" {
        Ok("logged_in".to_string())
    } else {
        Err("invalid_credentials".to_string())
    }
}
```

For complex error types, use `thiserror`:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum Error {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

impl serde::Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}

#[tauri::command]
fn my_command() -> Result<(), Error> {
    std::fs::File::open("path/to/file")?;
    Ok(())
}
```

#### Async Commands

Async commands run on a separate task and don't block the UI:

```rust
#[tauri::command]
async fn async_command(value: String) -> String {
    // Perform async work
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    value
}
```

**Important**: Async commands cannot use borrowed types like `&str` or `State<'_, Data>`. Use owned types like `String` or wrap in `Result`:

```rust
// Option 1: Use owned types
#[tauri::command]
async fn command(value: String) -> String {
    value
}

// Option 2: Wrap in Result
#[tauri::command]
async fn command(value: &str) -> Result<String, ()> {
    Ok(value.to_string())
}
```

#### Accessing AppHandle and Window

```rust
use tauri::{AppHandle, WebviewWindow};

#[tauri::command]
async fn my_command(
    app: AppHandle,
    window: WebviewWindow,
) -> Result<(), String> {
    println!("Window: {}", window.label());
    let app_dir = app.path().app_dir()?;
    Ok(())
}
```

#### Accessing Managed State

```rust
use std::sync::Mutex;

struct AppState {
    count: Mutex<u32>,
}

#[tauri::command]
fn increment(state: tauri::State<'_, AppState>) -> u32 {
    let mut count = state.count.lock().unwrap();
    *count += 1;
    *count
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState {
            count: Mutex::new(0),
        })
        .invoke_handler(tauri::generate_handler![increment])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### Events (Dynamic Communication)

Events are simpler but less type-safe than commands. Use for notifications, progress updates, or multi-consumer patterns.

#### Emitting Events from Frontend

```javascript
import { emit, emitTo } from '@tauri-apps/api/event';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';

// Global event (all listeners receive it)
emit('file-selected', '/path/to/file');

// Webview-specific event
const window = getCurrentWebviewWindow();
window.emit('route-changed', { url: window.location.href });

// Emit to specific webview
emitTo('settings', 'settings-update-requested', {
  key: 'notification',
  value: 'all',
});
```

#### Listening to Events in Frontend

```javascript
import { listen, once } from '@tauri-apps/api/event';

// Listen to global event
const unlisten = await listen('download-started', (event) => {
  console.log('Download started:', event.payload);
});

// Stop listening
unlisten();

// Listen once
await once('ready', (event) => {
  console.log('App ready');
});
```

#### Emitting Events from Rust

```rust
use tauri::{AppHandle, Emitter};

#[tauri::command]
fn download(app: AppHandle, url: String) {
    app.emit("download-started", &url).unwrap();
    
    for progress in [1, 15, 50, 80, 100] {
        app.emit("download-progress", progress).unwrap();
    }
    
    app.emit("download-finished", &url).unwrap();
}

// Webview-specific event
app.emit_to("login", "login-result", "loggedIn").unwrap();
```

#### Listening to Events in Rust

```rust
use tauri::Listener;

tauri::Builder::default()
    .setup(|app| {
        app.listen("download-started", |event| {
            println!("Download started: {}", event.payload());
        });
        Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
```

### Channels (Streaming Data)

Channels are optimized for streaming large amounts of data (file uploads, downloads, process output).

#### Rust Side

```rust
use tauri::ipc::Channel;
use tokio::io::AsyncReadExt;

#[tauri::command]
async fn load_file(
    path: std::path::PathBuf,
    reader: Channel<&[u8]>
) -> Result<(), String> {
    let mut file = tokio::fs::File::open(path)
        .await
        .map_err(|e| e.to_string())?;
    let mut chunk = vec![0; 4096];
    
    loop {
        let len = file.read(&mut chunk)
            .await
            .map_err(|e| e.to_string())?;
        if len == 0 {
            break;
        }
        reader.send(&chunk[..len])
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
```

#### Frontend Side

```javascript
import { invoke, Channel } from '@tauri-apps/api/core';

const onEvent = new Channel();

onEvent.onmessage = (message) => {
  console.log('Received chunk:', message);
};

await invoke('load_file', {
  path: '/path/to/file',
  onEvent,
});
```

## Security

### Capabilities

Capabilities define which permissions are granted to windows. They control access to commands and resources.

#### Capability File Structure

**src-tauri/capabilities/default.json**:
```json
{
  "identifier": "main-window",
  "description": "Capability for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:allow-close",
    "core:window:allow-hide"
  ]
}
```

#### Platform-Specific Capabilities

```json
{
  "identifier": "main-window",
  "windows": ["main"],
  "platforms": ["macOS", "windows"],
  "permissions": [
    "core:default"
  ]
}
```

#### Multiple Capabilities

Windows can have multiple capabilities. Permissions are merged:

```json
{
  "app": {
    "security": {
      "capabilities": [
        "main-window",
        "filesystem-access"
      ]
    }
  }
}
```

### Permissions

Permissions explicitly describe command privileges. They can:
- Enable/disable specific commands
- Define scopes (allowed/denied paths)
- Be grouped into permission sets

#### Permission Format

```json
{
  "identifier": "allow-read-file",
  "description": "Allows reading files",
  "commands": {
    "allow": ["read_file"]
  }
}
```

#### Scoped Permissions

```json
{
  "identifier": "allow-write-user-files",
  "description": "Allows writing to user directory",
  "commands": {
    "allow": ["write_file"]
  },
  "scope": {
    "allow": [
      {
        "path": "$HOME/**"
      }
    ]
  }
}
```

### Content Security Policy (CSP)

CSP helps prevent XSS attacks by restricting resource loading:

```json
{
  "app": {
    "security": {
      "csp": "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'"
    }
  }
}
```

For development, use `devCsp`:

```json
{
  "app": {
    "security": {
      "csp": "default-src 'self'",
      "devCsp": "default-src 'self' http://localhost:5173"
    }
  }
}
```

## Plugin Development

### Creating a Plugin

Initialize a new plugin project:

```bash
npx @tauri-apps/cli plugin new my-plugin
```

This creates:
```
tauri-plugin-my-plugin/
├── src/
│   ├── commands.rs      # Command definitions
│   ├── desktop.rs       # Desktop implementation
│   ├── mobile.rs        # Mobile implementation
│   ├── error.rs         # Error types
│   ├── lib.rs           # Plugin entry point
│   └── models.rs        # Shared structs
├── permissions/         # Permission files
├── guest-js/            # JavaScript API bindings
├── android/             # Android library (optional)
├── ios/                  # iOS Swift package (optional)
├── Cargo.toml
└── package.json
```

### Plugin Structure

#### lib.rs - Plugin Entry Point

```rust
use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("my-plugin")
        .setup(|app, api| {
            // Plugin initialization
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::my_command
        ])
        .build()
}
```

#### commands.rs - Define Commands

```rust
use tauri::command;

#[command]
pub async fn my_command(message: String) -> Result<String, String> {
    Ok(format!("Plugin received: {}", message))
}
```

#### Exposing Plugin API

Create a struct that users can access:

**src/lib.rs**:
```rust
pub struct MyPlugin {
    // Plugin state
}

impl MyPlugin {
    pub fn new() -> Self {
        Self {}
    }
}

// Extension trait for accessing plugin
pub trait MyPluginExt<R: Runtime> {
    fn my_plugin(&self) -> MyPlugin;
}

impl<R: Runtime, M: Manager<R>> MyPluginExt<R> for M {
    fn my_plugin(&self) -> MyPlugin {
        MyPlugin::new()
    }
}
```

**User's lib.rs**:
```rust
use tauri_plugin_my_plugin::MyPluginExt;

tauri::Builder::default()
    .plugin(tauri_plugin_my_plugin::init())
    .setup(|app| {
        let plugin = app.my_plugin();
        Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
```

### Plugin Configuration

Define config struct and use in plugin:

**src/lib.rs**:
```rust
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    pub timeout: usize,
}

pub fn init<R: Runtime>() -> TauriPlugin<R, Config> {
    Builder::new("my-plugin")
        .setup(|app, api| {
            let timeout = api.config().timeout;
            Ok(())
        })
        .build()
}
```

**User's tauri.conf.json**:
```json
{
  "plugins": {
    "my-plugin": {
      "timeout": 30
    }
  }
}
```

### Plugin Lifecycle Hooks

#### setup

Called when plugin is initialized:

```rust
Builder::new("my-plugin")
    .setup(|app, api| {
        // Initialize state, register mobile plugins, start background tasks
        app.manage(MyState::default());
        Ok(())
    })
```

#### on_navigation

Called when webview navigates:

```rust
Builder::new("my-plugin")
    .on_navigation(|window, url| {
        println!("Navigating to: {}", url);
        // Return false to cancel navigation
        url.scheme() != "forbidden"
    })
```

#### on_webview_ready

Called when new window is created:

```rust
Builder::new("my-plugin")
    .on_webview_ready(|window| {
        window.listen("content-loaded", |event| {
            println!("Content loaded");
        });
    })
```

#### on_event

Handle event loop events:

```rust
use tauri::RunEvent;

Builder::new("my-plugin")
    .on_event(|app, event| {
        match event {
            RunEvent::ExitRequested { api, .. } => {
                // Prevent exit
                api.prevent_exit();
            }
            RunEvent::Exit => {
                // Cleanup
            }
            _ => {}
        }
    })
```

#### on_drop

Called when plugin is destroyed:

```rust
Builder::new("my-plugin")
    .on_drop(|app| {
        // Cleanup resources
    })
```

### Plugin Permissions

#### Auto-Generated Permissions

In `build.rs`, list commands to auto-generate permissions:

```rust
const COMMANDS: &[&str] = &["upload", "download"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
```

This generates `allow-upload`, `deny-upload`, `allow-download`, `deny-download`.

#### Manual Permission Files

**permissions/allow-upload.toml**:
```toml
[[permission]]
identifier = "allow-upload"
description = "Enables the upload command"
commands.allow = ["upload"]
```

#### Permission Sets

Group related permissions:

**permissions/websocket.toml**:
```toml
[[set]]
identifier = "allow-websocket"
description = "Allows WebSocket operations"
permissions = ["allow-connect", "allow-send"]
```

#### Default Permission

**permissions/default.toml**:
```toml
[default]
description = "Default plugin permissions"
permissions = ["allow-upload"]
```

### Plugin Scopes

Define scope types for command-specific restrictions:

**src/scope.rs**:
```rust
use schemars::JsonSchema;

#[derive(Debug, JsonSchema)]
pub struct Entry {
    pub binary: String,
}
```

**build.rs**:
```rust
#[path = "src/scope.rs"]
mod scope;

const COMMANDS: &[&str] = &["spawn"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .global_scope_schema(schemars::schema_for!(scope::Entry))
        .build();
}
```

**src/commands.rs**:
```rust
use tauri::ipc::{CommandScope, GlobalScope};
use crate::scope::Entry;

#[command]
pub async fn spawn(
    command_scope: CommandScope<'_, Entry>,
    global_scope: GlobalScope<'_, Entry>,
) -> Result<(), String> {
    let allowed = command_scope.allows();
    let global_allowed = global_scope.allows();
    // Check permissions
    Ok(())
}
```

**User's capability file**:
```json
{
  "permissions": [
    {
      "identifier": "shell:allow-spawn",
      "allow": [
        {
          "binary": "node"
        }
      ]
    }
  ]
}
```

### JavaScript API Bindings

Create TypeScript bindings in `guest-js/index.ts`:

```typescript
import { invoke } from '@tauri-apps/api/core';

export async function myCommand(message: string): Promise<string> {
  return await invoke('plugin:my-plugin|my_command', { message });
}
```

Build and export from `package.json`:

```json
{
  "main": "dist-js/index.js",
  "types": "dist-js/index.d.ts"
}
```

### Mobile Plugin Development

#### Android (Kotlin)

**android/src/main/kotlin/MyPlugin.kt**:
```kotlin
package app.tauri.plugin

import app.tauri.annotation.Command
import app.tauri.plugin.Plugin

class MyPlugin : Plugin() {
    @Command
    fun myCommand(value: String): String {
        return "Android: $value"
    }
}
```

#### iOS (Swift)

**ios/Sources/MyPlugin/MyPlugin.swift**:
```swift
import Tauri
import SwiftUI

@objc public class MyPlugin: Plugin {
    @objc public func myCommand(_ value: String) -> String {
        return "iOS: \(value)"
    }
}
```

## Best Practices

1. **Security First**: Always use capabilities and permissions. Follow principle of least privilege.

2. **Error Handling**: Use proper error types with `thiserror` for better error messages.

3. **Async Commands**: Prefer async commands for I/O operations to avoid blocking the UI.

4. **State Management**: Use `manage()` for shared state, avoid global variables.

5. **Command Organization**: Group related commands in separate modules.

6. **Type Safety**: Leverage Rust's type system. Use proper serialization types.

7. **Plugin Design**: Keep plugins focused on a single responsibility.

8. **Documentation**: Document commands, permissions, and configuration options.

9. **Testing**: Test commands with various inputs and error cases.

10. **Performance**: Use channels for streaming data, events for notifications.

## Common Patterns

### File Operations

```rust
use tauri::api::path;

#[tauri::command]
fn read_file(path: String) -> Result<String, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?;
    Ok(content)
}
```

### Window Management

```rust
use tauri::Manager;

#[tauri::command]
fn create_window(app: AppHandle, label: String) -> Result<(), String> {
    tauri::WindowBuilder::new(
        &app,
        label,
        tauri::WindowUrl::App("new.html".into())
    )
    .build()
    .map_err(|e| e.to_string())?;
    Ok(())
}
```

### Progress Updates

```rust
#[tauri::command]
async fn process_data(
    app: AppHandle,
    data: Vec<u8>,
) -> Result<(), String> {
    let total = data.len();
    for (i, chunk) in data.chunks(100).enumerate() {
        // Process chunk
        let progress = (i * 100) / (total / 100);
        app.emit("progress", progress).unwrap();
    }
    Ok(())
}
```

For detailed configuration options and API references, see [reference.md](reference.md).
