# Window Size Sync Fix

## Problem

When resizing the Tauri window, Bevy's rendering surface did not match the actual window size. The viewport positions were updating correctly, but the underlying Bevy render target remained at its initial size (typically 1280x720).

## Root Cause

The issue had two parts:

1. **Initial window size mismatch**: When `BevyRuntime::new()` created the Bevy `App`, it used `Window::default()` which initializes with a default resolution (1280x720). While `replace_window_handle` correctly swapped the window handle, it didn't sync the window resolution.

2. **Window resize events not propagating**: The frontend used the browser's `window.resize` event to call `syncWindowSize()`. However, in Tauri, the browser's `resize` event **does not fire** when the user drags the window edges.

## Solution

### 1. Sync Window Size on Handle Replacement

Modified `replace_window_handle` in `src/window.rs` to sync Tauri's window size to Bevy when replacing the window handle:

```rust
pub fn replace_window_handle(
    mut commands: Commands,
    mut query: Query<(Entity, &'static RawHandleWrapperHolder, &mut Window)>,
    tauri_window: NonSend<WebviewWindow>,
) {
    let window_wrapper = WindowWrapper::new(tauri_window.clone());

    for (entity, handle_holder, mut window) in query.iter_mut() {
        // Replace window handle
        if let Ok(handle_wrapper) = RawHandleWrapper::new(&window_wrapper) {
            commands.entity(entity).insert(handle_wrapper.clone());
            *handle_holder.0.lock().unwrap() = Some(handle_wrapper);
        }

        // NEW: Sync window resolution to match Tauri's window
        if let Ok(tauri_size) = tauri_window.inner_size() {
            window.resolution = WindowResolution::new(tauri_size.width, tauri_size.height);
        }
    }
}
```

### 2. Use Tauri's Window Resize Listener

Modified `guest-js/index.ts` to use Tauri's `onResized()` listener instead of the browser's `resize` event:

```typescript
async init(): Promise<void> {
    // ... setup code ...

    // Set up Tauri window resize listener (NOT browser window.resize)
    const tauriWindow = getCurrentWindow();
    this.unlistenResize = await tauriWindow.onResized(async () => {
        await syncWindowSize();
        this.updateAllViewports();
    });

    this.startFrameLoop();
}
```

**Removed**: Browser's `window.addEventListener('resize', ...)` which doesn't fire in Tauri.

### 3. Clean Up Redundant Code

- Removed `windowResizeHandler` property (unused in Tauri)
- Removed all debug logging for cleaner production code
- Renamed `setupResizeHandlers()` to `setupResizeObserver()` for clarity

## Files Modified

| File | Changes |
|------|---------|
| `src/window.rs` | Added window size sync in `replace_window_handle` |
| `guest-js/index.ts` | Replaced browser resize listener with Tauri's `onResized`, added scroll event listener, added viewport clipping for partially visible elements |
| `src/commands.rs` | Cleaned debug logs |
| `src/viewport.rs` | Cleaned debug logs |
| `src/bevy_runtime.rs` | Cleaned debug logs |
| `src/desktop.rs` | Cleaned debug logs |

## Key Technical Details

### Window Resolution API

Bevy's `WindowResolution::new()` takes **physical pixels** as `u32` parameters:

```rust
window.resolution = WindowResolution::new(physical_width, physical_height);
```

This is different from logical/CSS pixels - Tauri's `innerSize()` returns physical pixels directly.

### Event Flow After Fix

1. User drags Tauri window edge
2. Tauri fires `onResized` event (native window event)
3. `syncWindowSize()` is called
4. `plugin:bevy|sync_window_size` command is invoked
5. `handle_window_resize()` updates Bevy's window resolution
6. `update_viewport()` system picks up new window size
7. Viewports are recalculated with correct physical coordinates

### Coordinate System Reminder

- **Viewport registry**: Stores normalized coordinates (0-1)
- **Camera viewport**: Uses physical pixel coordinates
- **Conversion**: `physical = normalized * window_physical_size`

The system correctly handles DPI variations because all calculations use physical pixels.

## Additional Fix: Scroll Event Handling

### Problem

When the window is resized and a scrollbar appears, scrolling the window causes viewport positions to become out of sync. This happens because `getBoundingClientRect()` returns positions relative to the visible viewport, which changes as the user scrolls.

### Solution

Added scroll event listener to `BevyViewportManager`:

```typescript
// In init() method
this.scrollHandler = () => {
  requestAnimationFrame(() => {
    this.updateAllViewports();
  });
};
window.addEventListener('scroll', this.scrollHandler, true);

// In destroy() method
if (this.scrollHandler) {
  window.removeEventListener('scroll', this.scrollHandler, true);
  this.scrollHandler = null;
}
```

**Note**: The `true` third argument enables capture phase listener, which may be needed in some bubbling scenarios.

## Additional Fix: Viewport Clipping for Partially Visible Elements

### Problem

When a UI element is partially outside the window boundaries (e.g., scrolled out of view or window resize causes clipping), the previous viewport calculation would incorrectly render content outside the visible area. This caused:
- Incorrect positioning when elements were partially above/left of the viewport (negative coordinates)
- No actual clipping of content that extended beyond window edges

### Solution

Modified `updateViewport()` in `guest-js/index.ts` to:
1. **Detect fully hidden elements**: Skip rendering entirely when element is completely outside the window
2. **Calculate visible intersection**: Clip viewport to only the visible portion of the element

```typescript
private updateViewport(id: string): void {
  // ... get element rect ...

  // Check if element is completely outside the window
  const isFullyOutside =
    rect.right < 0 ||
    rect.left > windowWidth ||
    rect.bottom < 0 ||
    rect.top > windowHeight;

  if (isFullyOutside) {
    // Set size to 0 to skip rendering
    setViewport({ id, x: 0, y: 0, width: 0, height: 0 });
    return;
  }

  // Calculate intersection of element with window (clipped to visible area)
  const visibleLeft = Math.max(0, rect.left);
  const visibleTop = Math.max(0, rect.top);
  const visibleRight = Math.min(windowWidth, rect.right);
  const visibleBottom = Math.min(windowHeight, rect.bottom);

  const visibleWidth = visibleRight - visibleLeft;
  const visibleHeight = visibleBottom - visibleTop;

  // Convert to normalized coordinates
  const x = visibleLeft / windowWidth;
  const y = visibleTop / windowHeight;
  const width = visibleWidth / windowWidth;
  const height = visibleHeight / windowHeight;

  setViewport({ id, x, y, width, height });
}
```

### Behavior Comparison

| Scenario | Before | After |
|----------|--------|-------|
| Element 50% above window | x=0, width=全宽 (错误) | x=0, width=实际可见宽度 |
| Element completely left | x=0 (错误位置) | width=0 (跳过渲染) |
| Element extends beyond right edge | width 被裁剪 | width 正确裁剪到可见部分 |

