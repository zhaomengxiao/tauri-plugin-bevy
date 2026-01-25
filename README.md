# Tauri Plugin Bevy

> A cross-platform Tauri 2.x plugin for integrating [Bevy](https://bevyengine.org/) 3D game engine with Tauri applications, featuring **multi-viewport rendering** capabilities.

[![License](https://img.shields.io/badge/License-MIT%2FApache-blue.svg)](LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri-2.9.5-orange.svg)](https://tauri.app/)
[![Bevy](https://img.shields.io/badge/Bevy-0.18-purple.svg)](https://bevyengine.org/)
[![Rust](https://img.shields.io/badge/Rust-1.77.2-orange.svg)](https://www.rust-lang.org/)

---

## ✨ Key Features

- **🖼️ Multi-Viewport Rendering** - Render Bevy 3D content to multiple DOM elements within a single Tauri window
- **🎮 External Frame Control** - Bevy's update loop controlled externally via `requestAnimationFrame`
- **🔲 Native Window Integration** - Uses the existing Tauri window instead of creating a duplicate Bevy window
- **⌨️ Keyboard Input Forwarding** - Forward keyboard events from frontend to Bevy
- **📐 Normalized Coordinates** - DPI-independent viewport positioning using 0-1 normalized coordinates
- **🚀 Auto Camera Creation** - Automatically creates cameras for new viewports with configurable presets
- **⚡ Batch Updates** - Efficient IPC calls for updating multiple viewports simultaneously
- **🪟 Automatic Window Sync** - Keeps Bevy's rendering surface synchronized with Tauri window size

---

## 🚀 Quick Start

### ⚠️ Critical: Window Transparency Configuration

**Before using the plugin, you MUST configure window transparency, or you won't see the Bevy 3D content!**

Bevy renders to the **back layer** of the Tauri window, while the frontend HTML/CSS renders to the **front layer**. If the frontend has a background color, it will completely block the Bevy rendering.

**Required Configuration (3 steps):**

1. **Tauri Configuration** (`src-tauri/tauri.conf.json`):
```json
{
  "app": {
    "windows": [{
      "transparent": true  // ← REQUIRED!
    }]
  }
}
```

2. **Global CSS** (`src/style.css`):
```css
html, body, #app {
  background: transparent;  /* ← REQUIRED! */
}
```

3. **Viewport Elements**:
```html
<div id="bevy-canvas" style="background: transparent;"></div>
```

📖 **For detailed explanation and troubleshooting, see the [User Manual - Window Transparency](USER_MANUAL.md#️⚠️-关键配置窗口透明度)**

---

### Installation

Add the plugin to your Tauri project:

```bash
# Install the Rust plugin
cargo add tauri-plugin-bevy

# Or add manually to Cargo.toml
tauri-plugin-bevy = "0.1.0"
```

### Basic Usage

```typescript
import { createBevyIntegration } from 'tauri-plugin-bevy-api';

// Initialize Bevy
const bevy = await createBevyIntegration();

// Register a viewport (DOM element)
const canvas = document.getElementById('bevy-canvas');
bevy.viewports.registerViewport('main', canvas);

// Enable keyboard input
bevy.input.attachKeyboardListeners();
```

### HTML

```html
<!-- IMPORTANT: Make sure to set background: transparent -->
<div id="bevy-canvas" style="width: 800px; height: 600px; background: transparent;"></div>
```

---

## 📚 Documentation

For comprehensive guides, API reference, examples, and troubleshooting:

| Document | Description |
|----------|-------------|
| **[User Manual](USER_MANUAL.md)** | Complete user guide with installation, API reference, examples |
| **⚠️ [Window Transparency Guide](USER_MANUAL.md#️⚠️-关键配置窗口透明度)** | **CRITICAL**: How to configure transparency - read this first! |
| **[Developer Guide](CLAUDE.md)** | Architecture details and development instructions |
| **[Testing Guide](TESTING.md)** | Testing strategies and procedures |

---

## 💡 Examples

### Multi-Viewport Layout

```typescript
import { createBevyIntegration } from 'tauri-plugin-bevy-api';

const bevy = await createBevyIntegration();

// Register multiple viewports
bevy.viewports.registerViewport('main', document.getElementById('main-view'));
bevy.viewports.registerViewport('pip', document.getElementById('pip-view'));
bevy.viewports.registerViewport('sidebar', document.getElementById('sidebar-view'));

// All viewports render automatically with different camera angles
```

### Manual Viewport Control

```typescript
import { setViewport, setViewportsBatch } from 'tauri-plugin-bevy-api';

// Update a single viewport
await setViewport({
  id: 'main',
  x: 0,
  y: 0,
  width: 0.5,
  height: 1
});

// Batch update multiple viewports (more efficient)
await setViewportsBatch([
  { id: 'main', x: 0, y: 0, width: 0.5, height: 1 },
  { id: 'pip', x: 0.75, y: 0.05, width: 0.2, height: 0.2 }
]);
```

Check out the [examples/tauri-app](examples/tauri-app/) directory for a complete working example.

---

## 🏗️ Project Structure

```
tauri-plugin-bevy/
├── src/                    # Rust source code
│   ├── lib.rs             # Plugin entry point
│   ├── commands.rs        # Tauri command handlers
│   ├── desktop.rs         # Desktop implementation
│   ├── bevy_runtime.rs    # Bevy runtime wrapper
│   ├── viewport.rs        # Multi-viewport system
│   ├── window.rs          # Window handle bridging
│   ├── auto_camera.rs     # Auto camera creation system
│   └── models.rs          # Request/response models
├── guest-js/              # TypeScript API
│   └── index.ts           # Frontend API definitions
├── examples/              # Example applications
│   └── tauri-app/         # Complete example app
├── permissions/           # Tauri capability permissions
└── dist-js/              # Built JavaScript output
```

---

## 🔧 Configuration

### ⚠️ Window Transparency (Required)

Bevy requires a transparent window to render correctly. **This configuration is mandatory - without it, you won't see any 3D content!**

**Complete configuration checklist:**

1. ✅ `src-tauri/tauri.conf.json` - Set `"transparent": true`
2. ✅ Global CSS - Set `html, body, #app { background: transparent; }`
3. ✅ Component styles - Set `:global(body) { background: transparent; }`
4. ✅ Viewport elements - Set `style="background: transparent;"`

**Why is this needed?**

```
┌─────────────────────────────┐
│  Frontend HTML/CSS (Front)  │ ← Must be transparent!
│  - If opaque → blocks Bevy   │
├─────────────────────────────┤
│  Bevy 3D Rendering (Back)   │ ← Bevy renders here
│  - Cameras, lights, 3D objs │
└─────────────────────────────┘
```

📖 **See [User Manual - Window Transparency](USER_MANUAL.md#️⚠️-关键配置窗口透明度) for detailed troubleshooting**

---

### Plugin Registration

Register the plugin in your Tauri app:

```rust
// src-tauri/src/lib.rs or main.rs
use tauri_plugin_bevy::BevyExt;

fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_bevy::init())  // Default configuration
        // OR with options:
        // .plugin(tauri_plugin_bevy::init_with_options(|options| {
        //     options.set_target_fps(60);
        //     options.set_transparent(true);
        // }))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

Add permissions to `src-tauri/capabilities/default.json`:

```json
{
  "capabilities": [
    {
      "identifier": "main",
      "description": "Core functionality",
      "permissions": [
        "core:default",
        "bevy:allow-is-bevy-ready",
        "bevy:allow-init-bevy",
        "bevy:allow-set-viewport",
        "bevy:allow-set-viewports-batch",
        "bevy:allow-inject-keyboard",
        "bevy:allow-get-viewport-count",
        "bevy:allow-list-viewports",
        "bevy:allow-remove-viewport",
        "bevy:allow-sync-window-size"
      ]
    }
  ]
}
```

---

## 🎯 Core Concepts

### Multi-Viewport Rendering

This plugin allows you to render Bevy 3D content to **multiple DOM elements** simultaneously, each with its own camera angle. This is useful for:

- **3D editors** with multiple viewports (top, side, perspective)
- **Mini-maps or PIP (Picture-in-Picture) displays**
- **Split-screen or multi-panel layouts**
- **Custom UI layouts with embedded 3D views**

### Normalized Coordinates

Viewport positions use **normalized coordinates (0-1)** relative to the window:

- `(0, 0)` = top-left corner
- `(1, 1)` = bottom-right corner
- Width/height of `0.5` = half the window size

This ensures DPI independence and consistent rendering across different screen sizes.

### Auto Camera System

When a new viewport is registered, the plugin automatically creates a camera with one of these presets:

- `front` - Front-facing view
- `top_down` - Top-down view
- `side` - Side view
- `isometric` - Isometric view
- `corner` - Corner diagonal view

---

## 🧪 Development

### Prerequisites

- **Rust** 1.77.2 or later
- **Node.js** and **pnpm** (for building TypeScript API)
- **Tauri CLI** (`cargo install tauri-cli`)

### Building

```bash
# Build Rust code
cargo build

# Build TypeScript API
pnpm build

# Run tests
cargo test

# Run example app
cd examples/tauri-app
pnpm install
pnpm tauri dev
```

### Running the Example App

```bash
cd examples/tauri-app
pnpm install
pnpm tauri dev
```

---

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

For development guidelines, see [CLAUDE.md](CLAUDE.md).

---

## 📝 License

This project is licensed under either of:

- MIT License ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)

at your option.

---

## 🙏 Acknowledgments

- [Bevy Engine](https://bevyengine.org/) - The awesome 3D game engine
- [Tauri](https://tauri.app/) - The cross-platform desktop app framework
- All contributors to this project

---

## 📮 Support

- 📖 Read the [User Manual](USER_MANUAL.md) for detailed documentation
- 🐛 Report issues on [GitHub Issues](https://github.com/yourusername/tauri-plugin-bevy/issues)
- 💬 Join the community discussions

---

**Made with ❤️ by the Tauri Plugin Bevy contributors**
