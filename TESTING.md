# Testing Guide for Tauri Plugin Bevy

This guide covers various testing approaches for the Bevy plugin.

## Table of Contents

1. [Unit Tests](#unit-tests)
2. [Integration Tests](#integration-tests)
3. [Manual Testing](#manual-testing)
4. [Testing Checklist](#testing-checklist)

---

## Unit Tests

Unit tests verify the correctness of individual modules and functions.

### Running Unit Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test module
cargo test viewport_test

# Run tests in a single file
cargo test --test viewport_test
```

### Test Files

- `tests/viewport_test.rs` - Tests for viewport registry functionality

### Writing New Unit Tests

Add tests in the `tests/` directory:

```rust
#[test]
fn test_something() {
    let result = your_function();
    assert_eq!(result, expected);
}
```

---

## Integration Tests

Integration tests verify the plugin works correctly with the Tauri application.

### Running the Example App

```bash
cd examples/tauri-app

# Install dependencies (first time only)
pnpm install

# Rebuild the plugin with latest changes
cd ../../
pnpm build
cd examples/tauri-app
pnpm install

# Run in development mode
pnpm tauri dev
```

### Building for Production

```bash
cd examples/tauri-app
pnpm tauri build
```

The built application will be in `src-tauri/target/release/bundle/`.

---

## Manual Testing

### 1. Multi-Viewport Rendering Test

Launch the example app and verify:

- [ ] Main viewport displays the 3D scene (rotating cube)
- [ ] PIP viewport shows a different camera angle
- [ ] Sidebar viewport shows a third angle
- [ ] All viewports render smoothly without artifacts

### 2. Viewport Management Test

Use the "Refresh Status" button and verify:

- [ ] Viewport count displays correctly (should be 3)
- [ ] Viewport IDs list includes: main, pip, sidebar
- [ ] Status shows "Bevy is ready!"

### 3. Window Resize Test

Resize the application window and verify:

- [ ] Viewports maintain their relative positions
- [ ] No rendering artifacts during resize
- [ ] Content scales correctly with window size

### 4. API Command Test

Open the browser developer console (F12) and run:

```javascript
import { isBevyReady, getViewportCount, listViewports } from 'tauri-plugin-bevy-api'

// Test isBevyReady
const ready = await isBevyReady()
console.log('Bevy ready:', ready)

// Test getViewportCount
const count = await getViewportCount()
console.log('Viewport count:', count)

// Test listViewports
const ids = await listViewports()
console.log('Viewport IDs:', ids)

// Test setViewport
import { setViewport } from 'tauri-plugin-bevy-api'
await setViewport({ id: 'main', x: 0, y: 0, width: 0.5, height: 0.5 })
```

### 5. Keyboard Input Test

This feature requires additional implementation. Test by:

```javascript
import { injectKeyboard } from 'tauri-plugin-bevy-api'

// Simulate key press
await injectKeyboard({ key: 'KeyW', pressed: true })
await injectKeyboard({ key: 'KeyW', pressed: false })
```

---

## Testing Checklist

### Pre-Release Checklist

- [ ] All unit tests pass (`cargo test`)
- [ ] Rust code compiles without warnings (`cargo clippy`)
- [ ] TypeScript API builds without warnings (`pnpm build`)
- [ ] Example app runs successfully
- [ ] Multi-viewport rendering works correctly
- [ ] Window resize handling works
- [ ] API commands respond correctly
- [ ] No memory leaks (check with Valgrind or similar on Linux)

### Platform-Specific Testing

#### Windows
```bash
cargo test --target x86_64-pc-windows-msvc
```

#### macOS
```bash
cargo test --target x86_64-apple-darwin
cargo test --target aarch64-apple-darwin  # Apple Silicon
```

#### Linux
```bash
cargo test --target x86_64-unknown-linux-gnu
```

---

## Debugging Tips

### Enable Debug Logging

Set the `RUST_LOG` environment variable:

```bash
# Windows PowerShell
$env:RUST_LOG="debug"

# Windows CMD
set RUST_LOG=debug

# Linux/macOS
export RUST_LOG=debug

# Then run
pnpm tauri dev
```

### View Bevy Logs

The plugin uses the `log` crate. Enable it in your `Cargo.toml`:

```toml
[dependencies]
log = "0.4"
env_logger = "0.10"
```

Initialize in your main.rs:

```rust
fn main() {
    env_logger::init();
    // ... rest of code
}
```

### Common Issues

**Issue**: Viewports not rendering
- **Solution**: Check that Bevy runtime is initialized. Use `isBevyReady()` to verify.

**Issue**: Incorrect viewport positions
- **Solution**: Ensure normalized coordinates (0-1) are calculated correctly relative to window size.

**Issue**: Build errors after updating plugin
- **Solution**: Run `pnpm build` in plugin root, then `pnpm install` in example app.

---

## Performance Testing

### Frame Rate Monitoring

Monitor frame rate in the Bevy app:

```rust
// In bevy_runtime.rs
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;

app.add_plugins(FrameTimeDiagnosticsPlugin::default());
```

### Memory Profiling

Use heap profiling tools:

- **Windows**: Visual Studio Diagnostic Tools
- **macOS**: Instruments
- **Linux**: Valgrind massif

```bash
valgrind --tool=massif path/to/app
```
