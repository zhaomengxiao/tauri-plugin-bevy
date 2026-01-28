//! Tauri Plugin Bevy - Guest JavaScript/TypeScript API
//!
//! This module provides both low-level command access and high-level APIs
//! for integrating Bevy 3D rendering into Tauri applications.

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';

// ============================================================================
// Type Definitions
// ============================================================================

/**
 * Configuration for a camera viewport.
 *
 * Uses normalized coordinates (0-1) relative to the window.
 * For example, a viewport covering the entire window would be:
 * `{ id: "main", x: 0, y: 0, width: 1, height: 1 }`
 *
 * Supports clipping information for proper viewport truncation when DOM elements
 * are partially outside the window bounds. When clipped, the viewport will
 * render the original scene content but only display the visible portion.
 */
export interface ViewportConfig {
  /** Unique identifier for this viewport */
  id: string;
  /** X position of the visible area in normalized coordinates (0-1) */
  x: number;
  /** Y position of the visible area in normalized coordinates (0-1) */
  y: number;
  /** Width of the visible area in normalized coordinates (0-1) */
  width: number;
  /** Height of the visible area in normalized coordinates (0-1) */
  height: number;
  /** Original width of the element before clipping (normalized 0-1). Optional - if not provided, no clipping is applied. */
  originalWidth?: number;
  /** Original height of the element before clipping (normalized 0-1). Optional - if not provided, no clipping is applied. */
  originalHeight?: number;
  /** Horizontal clip offset - portion of left side clipped (0-1 relative to original size). */
  clipOffsetX?: number;
  /** Vertical clip offset - portion of top side clipped (0-1 relative to original size). */
  clipOffsetY?: number;
}

/**
 * Keyboard input event for injecting into Bevy.
 */
export interface KeyboardInput {
  /** Key code (e.g., "KeyW", "Space", "Enter", "Escape") */
  key: string;
  /** Whether the key is pressed (true) or released (false) */
  pressed: boolean;
  /** Optional viewport ID for viewport-specific keyboard input */
  viewportId?: string;
}

/**
 * Mouse input event for injecting into Bevy.
 */
export interface MouseInput {
  /** Optional viewport ID for the mouse event */
  viewportId?: string;
  /** X position in normalized coordinates (0-1) */
  x: number;
  /** Y position in normalized coordinates (0-1) */
  y: number;
  /** Optional button identifier (e.g., "Left", "Right", "Middle") */
  button?: string;
  /** Whether the button is pressed (true) or released (false) */
  pressed: boolean;
  /** The type of mouse event ("move", "button", "wheel", "enter", "leave") */
  eventType?: string;
}

/**
 * Mouse event type enum.
 */
export type MouseEventType = 'move' | 'button' | 'wheel' | 'enter' | 'leave';

/**
 * Options for configuring the Bevy plugin.
 */
export interface BevyOptions {
  /** Target frame rate (default: 60) */
  targetFps?: number;
  /** Whether the window should be transparent (default: true) */
  transparent?: boolean;
  /** Whether to enable the Bevy UI plugin (default: false) */
  enableUi?: boolean;
  /** Whether to enable the Bevy audio plugin (default: false) */
  enableAudio?: boolean;
  /** Whether to enable the Bevy animation plugin (default: false) */
  enableAnimation?: boolean;
  /** Whether to enable the Bevy GLTF plugin (default: false) */
  enableGltf?: boolean;
}

/**
 * Camera preset names for common configurations.
 */
export type CameraPreset = 'front' | 'top_down' | 'side' | 'isometric' | 'corner';

/**
 * Camera transform for setting camera position and orientation.
 */
export interface CameraTransform {
  /** Camera position in 3D space [x, y, z] */
  position: [number, number, number];
  /** Point the camera looks at [x, y, z] */
  lookAt: [number, number, number];
  /** Up direction vector [x, y, z] (default: [0, 1, 0]) */
  up?: [number, number, number];
}

/**
 * Runtime state information.
 */
export interface RuntimeState {
  /** Whether the runtime is initialized and ready */
  ready: boolean;
  /** Whether the runtime exists (may exist but not ready) */
  exists: boolean;
  /** Current frame count */
  frameCount: number;
  /** Number of registered viewports */
  viewportCount: number;
}

/**
 * Entity information from the Bevy scene.
 */
export interface EntityInfo {
  /** Entity ID */
  id: string;
  /** Entity name if present */
  name?: string;
}

// ============================================================================
// Low-Level Command API
// ============================================================================

/**
 * Query if the Bevy runtime is ready.
 *
 * @returns Promise resolving to true if Bevy is initialized and ready
 */
export async function isBevyReady(): Promise<boolean> {
  return await invoke('plugin:bevy|is_bevy_ready');
}

/**
 * Update a single Bevy frame.
 *
 * This function is called via requestAnimationFrame to drive the Bevy render loop.
 *
 * @returns Promise resolving to the frame number
 */
export async function updateFrame(): Promise<number> {
  return await invoke('plugin:bevy|update_frame');
}

/**
 * Initialize the Bevy runtime.
 *
 * This command must be called before using any Bevy functionality.
 * It initializes the Bevy engine and prepares it for rendering.
 *
 * @returns Promise that resolves when Bevy is initialized
 */
export async function initBevy(): Promise<void> {
  await invoke('plugin:bevy|init_bevy');
}

/**
 * Update a camera viewport configuration.
 *
 * @param config - The viewport configuration with normalized coordinates
 * @returns Promise that resolves when the viewport is updated
 */
export async function setViewport(config: ViewportConfig): Promise<void> {
  await invoke('plugin:bevy|set_viewport', { config });
}

/**
 * Batch update multiple viewports in a single IPC call.
 * More efficient than calling setViewport multiple times.
 *
 * @param configs - Array of viewport configurations
 * @returns Promise that resolves when all viewports are updated
 */
export async function setViewportsBatch(configs: ViewportConfig[]): Promise<void> {
  await invoke('plugin:bevy|set_viewports_batch', { batch: { viewports: configs } });
}

/**
 * Inject keyboard input into Bevy from the frontend.
 *
 * Note: This command currently has limitations and requires mutable
 * access to the Bevy runtime.
 *
 * @param input - The keyboard input to inject
 * @returns Promise that resolves when input is injected
 */
export async function injectKeyboard(input: KeyboardInput): Promise<void> {
  await invoke('plugin:bevy|inject_keyboard', { key: input.key, pressed: input.pressed });
}

/**
 * Inject keyboard input into Bevy for a specific viewport.
 *
 * This allows different viewports to receive different keyboard input,
 * enabling per-viewport keyboard control.
 *
 * @param key - The key code
 * @param pressed - Whether the key is pressed
 * @param viewportId - The viewport ID to receive the keyboard event
 * @returns Promise that resolves when input is injected
 */
export async function injectKeyboardViewport(key: string, pressed: boolean, viewportId: string): Promise<void> {
  await invoke('plugin:bevy|inject_keyboard_viewport', { key, pressed, viewportId });
}

/**
 * Inject mouse input into Bevy from the frontend.
 *
 * @param input - The mouse input to inject
 * @returns Promise that resolves when input is injected
 */
export async function injectMouse(input: MouseInput): Promise<void> {
  await invoke('plugin:bevy|inject_mouse', { input });
}

/**
 * Get the number of registered viewports.
 *
 * @returns Promise resolving to the viewport count
 */
export async function getViewportCount(): Promise<number> {
  return await invoke('plugin:bevy|get_viewport_count');
}

/**
 * List all registered viewport IDs.
 *
 * @returns Promise resolving to an array of viewport IDs
 */
export async function listViewports(): Promise<string[]> {
  return await invoke('plugin:bevy|list_viewports');
}

/**
 * Remove a viewport by ID.
 *
 * @param id - The viewport ID to remove
 * @returns Promise resolving to true if the viewport was removed
 */
export async function removeViewport(id: string): Promise<boolean> {
  return await invoke('plugin:bevy|remove_viewport', { id });
}

/**
 * Legacy ping command (kept for compatibility).
 *
 * @param value - Optional value to echo back
 * @returns Promise resolving to the echoed value or "pong"
 */
export async function ping(value?: string): Promise<string> {
  return await invoke('plugin:bevy|ping', { value });
}

/**
 * Sync Bevy's window size with the current Webview window.
 */
export async function syncWindowSize(): Promise<void> {
  const tauriWindow = getCurrentWindow();
  const size = await tauriWindow.innerSize();
  await invoke('plugin:bevy|sync_window_size', { width: size.width, height: size.height });
}

/**
 * Reset the Bevy runtime to allow re-initialization after errors.
 *
 * This will drop the existing runtime (if any) and clear the bevy_ready flag,
 * allowing init_bevy to be called again.
 *
 * @returns Promise that resolves when the runtime is reset
 */
export async function resetRuntime(): Promise<void> {
  await invoke('plugin:bevy|reset_runtime');
}

/**
 * Get the current runtime state.
 *
 * @returns Promise resolving to the runtime state
 */
export async function getRuntimeState(): Promise<RuntimeState> {
  return await invoke('plugin:bevy|get_runtime_state');
}

/**
 * Set a camera preset for a viewport.
 *
 * This sets the camera to a predefined configuration (front, top_down, side, etc.).
 *
 * @param viewportId - The viewport ID
 * @param preset - The camera preset to use
 * @returns Promise that resolves when the camera is configured
 */
export async function setCameraPreset(viewportId: string, preset: CameraPreset): Promise<void> {
  await invoke('plugin:bevy|set_camera_preset', {
    request: { viewportId, preset }
  });
}

/**
 * Set a camera transform for a viewport.
 *
 * This directly sets the camera's position and orientation.
 *
 * @param viewportId - The viewport ID
 * @param transform - The camera transform
 * @returns Promise that resolves when the camera is configured
 */
export async function setCameraTransform(viewportId: string, transform: CameraTransform): Promise<void> {
  await invoke('plugin:bevy|set_camera_transform', {
    request: { viewportId, transform }
  });
}

/**
 * Get the current transform for a viewport's camera.
 *
 * @param viewportId - The viewport ID
 * @returns Promise resolving to the camera transform, or null if not found
 */
export async function getCameraTransform(viewportId: string): Promise<CameraTransform | null> {
  const response = await invoke<{ viewportId: string; transform: CameraTransform | null }>('plugin:bevy|get_camera_transform', {
    request: { viewportId }
  });
  return response.transform;
}

/**
 * Set keyboard focus to a specific viewport.
 *
 * This determines which viewport receives keyboard input events.
 *
 * @param viewportId - The viewport ID to receive keyboard focus
 * @returns Promise that resolves when focus is set
 */
export async function setViewportFocus(viewportId: string): Promise<void> {
  await invoke('plugin:bevy|set_viewport_focus', {
    request: { viewportId }
  });
}

/**
 * Get the current keyboard focus viewport.
 *
 * @returns Promise resolving to the focused viewport ID, or null if no focus
 */
export async function getViewportFocus(): Promise<string | null> {
  return await invoke('plugin:bevy|get_viewport_focus');
}

/**
 * List entities in the Bevy scene.
 *
 * @param filter - Filter type: "named" (entities with names), "cameras", or "all"
 * @returns Promise resolving to list of entities
 */
export async function listEntities(filter: 'named' | 'cameras' | 'all' = 'named'): Promise<EntityInfo[]> {
  const response = await invoke<{ entities: EntityInfo[] }>('plugin:bevy|list_entities', {
    request: { filter }
  });
  return response.entities;
}

// ============================================================================
// High-Level API Classes
// ============================================================================

/**
 * Manages Bevy viewports, automatically tracking DOM elements
 * and updating viewport positions as the window resizes.
 */
export class BevyViewportManager {
  private viewports = new Map<string, HTMLElement>();
  private resizeObserver: ResizeObserver | null = null;
  private ready: boolean = false;
  private frameLoopId: number | null = null;
  private unlistenResize: (() => void) | null = null;
  private unlistenClose: (() => void) | null = null;
  private scrollHandler: (() => void) | null = null;
  private isDestroyed: boolean = false;

  // Cache previous viewport configs for diff detection
  private previousConfigs = new Map<string, ViewportConfig>();
  // Throttle control
  private updateScheduled: boolean = false;
  private updateRafId: number | null = null;
  // Minimum change threshold (in normalized coordinates) to trigger an update
  private readonly updateThreshold: number;
  // Use batch updates for better performance
  private readonly useBatchUpdates: boolean;

  constructor(options?: { updateThreshold?: number; useBatchUpdates?: boolean }) {
    this.updateThreshold = options?.updateThreshold ?? 0.001; // 0.1% minimum change
    this.useBatchUpdates = options?.useBatchUpdates ?? true;
  }

  /**
   * Initialize the viewport manager.
   *
   * Waits for Bevy to be ready before setting up tracking and frame loop.
   */
  async init(): Promise<void> {
    this.ready = await isBevyReady();
    if (!this.ready) {
      // Wait for bevy-ready event
      await new Promise<void>((resolve) => {
        const unlisten = listen<boolean>('bevy-ready', () => {
          this.ready = true;
          unlisten.then((u) => u());
          resolve();
        });
      });
    }

    // Set up resize handler for container elements
    this.setupResizeObserver();

    // Set up scroll listener for viewport position updates
    this.scrollHandler = () => {
      this.scheduleUpdate();
    };
    window.addEventListener('scroll', this.scrollHandler, true);

    // Sync Bevy window size before starting the render loop
    await syncWindowSize();

    // Set up Tauri window resize listener
    const tauriWindow = getCurrentWindow();
    this.unlistenResize = await tauriWindow.onResized(async () => {
      await syncWindowSize();
      this.scheduleUpdate();
    });

    // Set up window close listener to stop frame loop before window is destroyed
    // This prevents "PostMessage failed" errors when closing the app
    this.unlistenClose = await tauriWindow.onCloseRequested((event) => {
      // Stop the frame loop first to prevent IPC calls during shutdown
      // Use synchronous cleanup to avoid blocking the close event
      this.isDestroyed = true;
      this.stopFrameLoop();
      // Don't call event.preventDefault() - allow the window to close
    });

    // Start the render loop
    this.startFrameLoop();
  }

  /**
   * Register a viewport for automatic tracking.
   *
   * @param id - Unique identifier for this viewport
   * @param element - The DOM element to track
   */
  registerViewport(id: string, element: HTMLElement): void {
    this.viewports.set(id, element);

    // Update viewport immediately
    this.updateViewport(id);

    // Track element size changes
    if (this.resizeObserver) {
      this.resizeObserver.observe(element);
    }
  }

  /**
   * Unregister a viewport.
   *
   * @param id - The viewport ID to unregister
   */
  unregisterViewport(id: string): void {
    const element = this.viewports.get(id);
    if (element && this.resizeObserver) {
      this.resizeObserver.unobserve(element);
    }
    this.viewports.delete(id);
    this.previousConfigs.delete(id);
    removeViewport(id);
  }

  /**
   * Schedule a batched update (throttled).
   * Multiple calls within the same frame will result in only one update.
   */
  private scheduleUpdate(): void {
    if (this.updateScheduled) {
      return; // Already scheduled
    }
    this.updateScheduled = true;

    if (this.updateRafId !== null) {
      cancelAnimationFrame(this.updateRafId);
    }

    this.updateRafId = requestAnimationFrame(() => {
      this.updateAllViewports();
      this.updateScheduled = false;
      this.updateRafId = null;
    });
  }

  /**
   * Update all registered viewports.
   * Uses batch update when enabled for better performance.
   */
  updateAllViewports(): void {
    if (this.useBatchUpdates) {
      this.updateAllViewportsBatch();
    } else {
      for (const id of this.viewports.keys()) {
        this.updateViewport(id);
      }
    }
  }

  /**
   * Batch update all viewports in a single IPC call.
   * More efficient when updating multiple viewports.
   */
  private updateAllViewportsBatch(): void {
    const configs: ViewportConfig[] = [];

    for (const id of this.viewports.keys()) {
      const config = this.calculateViewportConfig(id);
      if (config) {
        const previous = this.previousConfigs.get(id);
        // First time or changed significantly
        if (!previous || this.configDiffers(config, previous)) {
          configs.push(config);
          this.previousConfigs.set(id, config);
        }
      }
    }

    // Send all updates in a single IPC call
    if (configs.length > 0) {
      setViewportsBatch(configs).catch((e) => {
        console.error('[BevyViewportManager] Batch update failed:', e);
      });
    }
  }

  /**
   * Check if two configs differ significantly.
   */
  private configDiffers(a: ViewportConfig, b: ViewportConfig): boolean {
    return (
      Math.abs(a.x - b.x) > this.updateThreshold ||
      Math.abs(a.y - b.y) > this.updateThreshold ||
      Math.abs(a.width - b.width) > this.updateThreshold ||
      Math.abs(a.height - b.height) > this.updateThreshold
    );
  }

  /**
   * Destroy the viewport manager and clean up resources.
   */
  destroy(): void {
    this.isDestroyed = true;
    this.stopFrameLoop();
    if (this.resizeObserver) {
      this.resizeObserver.disconnect();
      this.resizeObserver = null;
    }
    if (this.unlistenResize) {
      this.unlistenResize();
      this.unlistenResize = null;
    }
    if (this.unlistenClose) {
      this.unlistenClose();
      this.unlistenClose = null;
    }
    if (this.scrollHandler) {
      window.removeEventListener('scroll', this.scrollHandler, true);
      this.scrollHandler = null;
    }
    if (this.updateRafId !== null) {
      cancelAnimationFrame(this.updateRafId);
      this.updateRafId = null;
    }
    this.viewports.clear();
    this.previousConfigs.clear();
  }

  /**
   * Start the render loop using requestAnimationFrame.
   */
  private startFrameLoop(): void {
    if (this.frameLoopId !== null) {
      return; // Already running
    }

    let consecutiveErrors = 0;
    const MAX_CONSECUTIVE_ERRORS = 10;

    const loop = async () => {
      // Check if destroyed before proceeding
      if (this.isDestroyed) {
        this.frameLoopId = null;
        return;
      }

      try {
        // Call update synchronously - wait for it to complete
        await updateFrame();
        consecutiveErrors = 0; // Reset error counter on success
      } catch (e) {
        consecutiveErrors++;
        // Suppress errors during window shutdown (common cause of 0x80070578)
        if (!this.isDestroyed) {
          console.error(`[BevyViewportManager] Frame update error (${consecutiveErrors}/${MAX_CONSECUTIVE_ERRORS}):`, e);
        }

        // Stop loop after too many consecutive errors
        if (consecutiveErrors >= MAX_CONSECUTIVE_ERRORS) {
          console.error('[BevyViewportManager] Too many consecutive errors, stopping frame loop');
          this.frameLoopId = null;
          return;
        }
      }

      // Schedule next frame only if not destroyed
      if (!this.isDestroyed) {
        this.frameLoopId = requestAnimationFrame(loop);
      } else {
        this.frameLoopId = null;
      }
    };

    this.frameLoopId = requestAnimationFrame(loop);
  }

  /**
   * Stop the render loop.
   */
  private stopFrameLoop(): void {
    if (this.frameLoopId !== null) {
      cancelAnimationFrame(this.frameLoopId);
      this.frameLoopId = null;
    }
  }

  /**
   * Check if a specific viewport exists.
   */
  hasViewport(id: string): boolean {
    return this.viewports.has(id);
  }

  /**
   * Get the number of registered viewports.
   */
  get count(): number {
    return this.viewports.size;
  }

  /**
   * Check if the manager is ready.
   */
  get isReady(): boolean {
    return this.ready;
  }

  private setupResizeObserver(): void {
    // Observe container resizes
    this.resizeObserver = new ResizeObserver(() => {
      this.scheduleUpdate();
    });
  }

  /**
   * Calculate viewport configuration for a single viewport.
   * Returns the config or null if viewport is not visible.
   *
   * When the element is partially outside the window (clipped), this function
   * calculates both the visible area and the clipping information so that
   * Bevy can render the scene correctly without scaling - only clipping.
   */
  private calculateViewportConfig(id: string): ViewportConfig | null {
    const element = this.viewports.get(id);
    if (!element) return null;

    const rect = element.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) {
      return { id, x: 0, y: 0, width: 0, height: 0 };
    }

    const windowWidth = window.innerWidth;
    const windowHeight = window.innerHeight;

    // Check if element is completely outside the window
    const isFullyOutside =
      rect.right < 0 ||
      rect.left > windowWidth ||
      rect.bottom < 0 ||
      rect.top > windowHeight;

    if (isFullyOutside) {
      return { id, x: 0, y: 0, width: 0, height: 0 };
    }

    // Calculate intersection of element with window (clipped to visible area)
    const visibleLeft = Math.max(0, rect.left);
    const visibleTop = Math.max(0, rect.top);
    const visibleRight = Math.min(windowWidth, rect.right);
    const visibleBottom = Math.min(windowHeight, rect.bottom);

    // Should not happen due to isFullyOutside check, but keep for safety
    if (visibleRight <= visibleLeft || visibleBottom <= visibleTop) {
      return { id, x: 0, y: 0, width: 0, height: 0 };
    }

    const visibleWidth = visibleRight - visibleLeft;
    const visibleHeight = visibleBottom - visibleTop;

    // Convert visible area to normalized coordinates
    const x = visibleLeft / windowWidth;
    const y = visibleTop / windowHeight;
    const width = visibleWidth / windowWidth;
    const height = visibleHeight / windowHeight;

    // Calculate original element size in normalized coordinates
    const originalWidth = rect.width / windowWidth;
    const originalHeight = rect.height / windowHeight;

    // Check if the element is clipped (partially outside window)
    const isClipped =
      rect.left < 0 ||
      rect.top < 0 ||
      rect.right > windowWidth ||
      rect.bottom > windowHeight;

    if (isClipped) {
      // Calculate clip offsets - how much of the element is cut off from each side
      // These are in normalized coordinates relative to the original element size (0-1)
      const leftClipped = Math.max(0, -rect.left);
      const topClipped = Math.max(0, -rect.top);

      // Convert to normalized (0-1) relative to original element size
      const clipOffsetX = rect.width > 0 ? leftClipped / rect.width : 0;
      const clipOffsetY = rect.height > 0 ? topClipped / rect.height : 0;

      return {
        id,
        x,
        y,
        width,
        height,
        originalWidth,
        originalHeight,
        clipOffsetX,
        clipOffsetY,
      };
    }

    // No clipping - return simple config without clipping info
    return { id, x, y, width, height };
  }

  /**
   * Update a single viewport immediately (used during registration).
   * This bypasses batching for initial setup.
   */
  private updateViewport(id: string): void {
    const config = this.calculateViewportConfig(id);
    if (config) {
      setViewport(config);
      this.previousConfigs.set(id, config);
    }
  }
}

/**
 * Manages keyboard input forwarding to Bevy.
 *
 * Attaches event listeners to the window to capture keyboard
 * events and forward them to the Bevy engine.
 */
export class BevyInputManager {
  private keyDownListener: ((event: KeyboardEvent) => void) | null = null;
  private keyUpListener: ((event: KeyboardEvent) => void) | null = null;
  private attached: boolean = false;

  /**
   * Attach keyboard event listeners to the window.
   *
   * @param onKeyDown - Optional callback for key down events
   * @param onKeyUp - Optional callback for key up events
   */
  attachKeyboardListeners(
    onKeyDown?: (event: KeyboardEvent) => void,
    onKeyUp?: (event: KeyboardEvent) => void
  ): void {
    if (this.attached) return;

    this.keyDownListener = (event: KeyboardEvent) => {
      const key = this.convertKeyEvent(event);
      if (key) {
        injectKeyboard({ key, pressed: true });
      }
      onKeyDown?.(event);
    };

    this.keyUpListener = (event: KeyboardEvent) => {
      const key = this.convertKeyEvent(event);
      if (key) {
        injectKeyboard({ key, pressed: false });
      }
      onKeyUp?.(event);
    };

    window.addEventListener('keydown', this.keyDownListener);
    window.addEventListener('keyup', this.keyUpListener);
    this.attached = true;
  }

  /**
   * Detach keyboard event listeners.
   */
  detachKeyboardListeners(): void {
    if (!this.attached) return;

    if (this.keyDownListener) {
      window.removeEventListener('keydown', this.keyDownListener);
      this.keyDownListener = null;
    }
    if (this.keyUpListener) {
      window.removeEventListener('keyup', this.keyUpListener);
      this.keyUpListener = null;
    }
    this.attached = false;
  }

  /**
   * Check if listeners are currently attached.
   */
  get isAttached(): boolean {
    return this.attached;
  }

  /**
   * Set keyboard focus to a specific viewport.
   *
   * When a viewport has keyboard focus, keyboard events will be
   * directed to that viewport. Use this to implement multi-viewport
   * keyboard control.
   *
   * @param viewportId - The viewport ID to receive keyboard focus
   *
   * @example
   * ```ts
   * bevy.input.setViewportFocus('main');
   * // Now keyboard events go to the 'main' viewport
   * ```
   */
  async setViewportFocus(viewportId: string): Promise<void> {
    await setViewportFocus(viewportId);
  }

  /**
   * Get the current keyboard focus viewport.
   *
   * @returns Promise resolving to the focused viewport ID, or null if no focus
   */
  async getViewportFocus(): Promise<string | null> {
    return await getViewportFocus();
  }

  private convertKeyEvent(event: KeyboardEvent): string | null {
    // Map keyboard events to Bevy key codes
    const code = event.code;

    // Handle special keys
    switch (code) {
      case 'Space':
        return 'Space';
      case 'Enter':
        return 'Enter';
      case 'Escape':
        return 'Escape';
      case 'ShiftLeft':
      case 'ShiftRight':
        return 'Shift';
      case 'ControlLeft':
      case 'ControlRight':
        return 'Control';
      case 'AltLeft':
      case 'AltRight':
        return 'Alt';
    }

    // Handle letter keys (KeyA, KeyB, etc.)
    if (code.startsWith('Key') && code.length === 4) {
      return code;
    }

    // Handle digit keys (Digit0-9)
    if (code.startsWith('Digit') && code.length === 6) {
      return code;
    }

    // Fall back to the key itself for single characters
    if (event.key.length === 1) {
      return event.key;
    }

    return null;
  }

  /**
   * Attach viewport-specific keyboard event listeners.
   * This sends keyboard events to a specific viewport instead of globally.
   *
   * @param viewportId - The viewport ID to send keyboard events to
   * @param onKeyDown - Optional callback for key down events
   * @param onKeyUp - Optional callback for key up events
   */
  attachViewportKeyboardListeners(
    viewportId: string,
    onKeyDown?: (event: KeyboardEvent) => void,
    onKeyUp?: (event: KeyboardEvent) => void
  ): void {
    if (this.attached) return;

    this.keyDownListener = (event: KeyboardEvent) => {
      const key = this.convertKeyEvent(event);
      if (key) {
        injectKeyboardViewport(key, true, viewportId);
      }
      onKeyDown?.(event);
    };

    this.keyUpListener = (event: KeyboardEvent) => {
      const key = this.convertKeyEvent(event);
      if (key) {
        injectKeyboardViewport(key, false, viewportId);
      }
      onKeyUp?.(event);
    };

    window.addEventListener('keydown', this.keyDownListener);
    window.addEventListener('keyup', this.keyUpListener);
    this.attached = true;
  }
}

/**
 * Manages mouse input forwarding to Bevy for specific viewports.
 *
 * Attaches event listeners to viewport DOM elements to capture mouse
 * events and forward them to the Bevy engine with viewport coordinates.
 */
export class BevyMouseInputManager {
  private viewportElements = new Map<string, HTMLElement>();
  private mouseMoveListeners = new Map<string, (event: MouseEvent) => void>();
  private mouseDownListeners = new Map<string, (event: MouseEvent) => void>();
  private mouseUpListeners = new Map<string, (event: MouseEvent) => void>();
  private mouseEnterListeners = new Map<string, (event: MouseEvent) => void>();
  private mouseLeaveListeners = new Map<string, (event: MouseEvent) => void>();
  private contextMenuListeners = new Map<string, (event: MouseEvent) => void>();

  /**
   * Attach mouse event listeners to a viewport element.
   *
   * @param viewportId - The viewport ID
   * @param element - The DOM element to attach listeners to
   * @param onMouseEvent - Optional callback for all mouse events
   */
  attachViewportMouseListeners(
    viewportId: string,
    element: HTMLElement,
    onMouseEvent?: (event: MouseEvent, viewportId: string) => void
  ): void {
    // Remove existing listeners if any
    this.detachViewportMouseListeners(viewportId);

    // Helper to calculate normalized position within the VISIBLE part of the viewport.
    // When the element is clipped (partially outside the window), we need to calculate
    // the position relative to the visible area, not the full element bounds.
    // This ensures coordinates are consistent with the viewport data sent to Bevy.
    const getNormalizedPosition = (event: MouseEvent): { x: number; y: number } => {
      const rect = element.getBoundingClientRect();
      const windowWidth = window.innerWidth;
      const windowHeight = window.innerHeight;

      // Calculate visible bounds (clipped to window)
      const visibleLeft = Math.max(0, rect.left);
      const visibleTop = Math.max(0, rect.top);
      const visibleRight = Math.min(windowWidth, rect.right);
      const visibleBottom = Math.min(windowHeight, rect.bottom);
      const visibleWidth = visibleRight - visibleLeft;
      const visibleHeight = visibleBottom - visibleTop;

      // If visible area has no size, return center
      if (visibleWidth <= 0 || visibleHeight <= 0) {
        return { x: 0.5, y: 0.5 };
      }

      // Calculate position relative to visible area
      return {
        x: (event.clientX - visibleLeft) / visibleWidth,
        y: (event.clientY - visibleTop) / visibleHeight,
      };
    };

    // Mouse move
    const mouseMoveListener = (event: MouseEvent) => {
      const pos = getNormalizedPosition(event);
      injectMouse({
        viewportId,
        x: pos.x,
        y: pos.y,
        eventType: 'move',
        pressed: false,
      });
      onMouseEvent?.(event, viewportId);
    };

    // Mouse down
    const mouseDownListener = (event: MouseEvent) => {
      const pos = getNormalizedPosition(event);
      const button = this.getMouseButton(event.button);
      injectMouse({
        viewportId,
        x: pos.x,
        y: pos.y,
        button,
        pressed: true,
        eventType: 'button',
      });
      onMouseEvent?.(event, viewportId);
    };

    // Mouse up
    const mouseUpListener = (event: MouseEvent) => {
      const pos = getNormalizedPosition(event);
      const button = this.getMouseButton(event.button);
      injectMouse({
        viewportId,
        x: pos.x,
        y: pos.y,
        button,
        pressed: false,
        eventType: 'button',
      });
      onMouseEvent?.(event, viewportId);
    };

    // Mouse enter
    const mouseEnterListener = (event: MouseEvent) => {
      injectMouse({
        viewportId,
        x: 0,
        y: 0,
        eventType: 'enter',
        pressed: false,
      });
      onMouseEvent?.(event, viewportId);
    };

    // Mouse leave
    const mouseLeaveListener = (event: MouseEvent) => {
      injectMouse({
        viewportId,
        x: 0,
        y: 0,
        eventType: 'leave',
        pressed: false,
      });
      onMouseEvent?.(event, viewportId);
    };

    // Context menu (prevent default)
    const contextMenuListener = (event: MouseEvent) => {
      event.preventDefault();
    };

    // Store listeners and element reference
    this.mouseMoveListeners.set(viewportId, mouseMoveListener);
    this.mouseDownListeners.set(viewportId, mouseDownListener);
    this.mouseUpListeners.set(viewportId, mouseUpListener);
    this.mouseEnterListeners.set(viewportId, mouseEnterListener);
    this.mouseLeaveListeners.set(viewportId, mouseLeaveListener);
    this.contextMenuListeners.set(viewportId, contextMenuListener);
    this.viewportElements.set(viewportId, element);

    // Attach listeners to element
    element.addEventListener('mousemove', mouseMoveListener);
    element.addEventListener('mousedown', mouseDownListener);
    element.addEventListener('mouseup', mouseUpListener);
    element.addEventListener('mouseenter', mouseEnterListener);
    element.addEventListener('mouseleave', mouseLeaveListener);
    element.addEventListener('contextmenu', contextMenuListener);
  }

  /**
   * Detach mouse event listeners from a viewport.
   *
   * @param viewportId - The viewport ID
   */
  detachViewportMouseListeners(viewportId: string): void {
    const element = this.viewportElements.get(viewportId);
    if (!element) return;

    const mouseMoveListener = this.mouseMoveListeners.get(viewportId);
    const mouseDownListener = this.mouseDownListeners.get(viewportId);
    const mouseUpListener = this.mouseUpListeners.get(viewportId);
    const mouseEnterListener = this.mouseEnterListeners.get(viewportId);
    const mouseLeaveListener = this.mouseLeaveListeners.get(viewportId);
    const contextMenuListener = this.contextMenuListeners.get(viewportId);

    if (mouseMoveListener) {
      element.removeEventListener('mousemove', mouseMoveListener);
      this.mouseMoveListeners.delete(viewportId);
    }
    if (mouseDownListener) {
      element.removeEventListener('mousedown', mouseDownListener);
      this.mouseDownListeners.delete(viewportId);
    }
    if (mouseUpListener) {
      element.removeEventListener('mouseup', mouseUpListener);
      this.mouseUpListeners.delete(viewportId);
    }
    if (mouseEnterListener) {
      element.removeEventListener('mouseenter', mouseEnterListener);
      this.mouseEnterListeners.delete(viewportId);
    }
    if (mouseLeaveListener) {
      element.removeEventListener('mouseleave', mouseLeaveListener);
      this.mouseLeaveListeners.delete(viewportId);
    }
    if (contextMenuListener) {
      element.removeEventListener('contextmenu', contextMenuListener);
      this.contextMenuListeners.delete(viewportId);
    }

    this.viewportElements.delete(viewportId);
  }

  /**
   * Detach all viewport mouse listeners.
   */
  detachAll(): void {
    const viewportIds = Array.from(this.viewportElements.keys());
    for (const viewportId of viewportIds) {
      this.detachViewportMouseListeners(viewportId);
    }
  }

  /**
   * Check if a viewport has mouse listeners attached.
   *
   * @param viewportId - The viewport ID
   */
  hasViewportListeners(viewportId: string): boolean {
    return this.viewportElements.has(viewportId);
  }

  /**
   * Get all viewport IDs with mouse listeners.
   */
  get activeViewports(): string[] {
    return Array.from(this.viewportElements.keys());
  }

  private getMouseButton(button: number): string | undefined {
    switch (button) {
      case 0:
        return 'Left';
      case 1:
        return 'Middle';
      case 2:
        return 'Right';
      default:
        return undefined;
    }
  }
}

/**
 * Camera preset constants for easy reference.
 */
export const CameraPresets = {
  /** Front-facing camera */
  Front: 'front' as const,
  /** Top-down camera */
  TopDown: 'top_down' as const,
  /** Side camera (from right) */
  Side: 'side' as const,
  /** Isometric camera */
  Isometric: 'isometric' as const,
  /** Corner camera (diagonal view) */
  Corner: 'corner' as const,
} as const;

/**
 * Manages camera configuration for viewports.
 *
 * Provides methods to set camera presets and custom transforms.
 */
export class BevyCameraManager {
  /**
   * Set a camera preset for a viewport.
   *
   * Presets provide quick access to common camera configurations.
   *
   * @param viewportId - The viewport ID
   * @param preset - The camera preset to use
   *
   * @example
   * ```ts
   * bevy.cameras.setPreset('main', CameraPresets.Isometric);
   * // or
   * bevy.cameras.setPreset('main', 'isometric');
   * ```
   */
  async setPreset(viewportId: string, preset: CameraPreset): Promise<void> {
    await setCameraPreset(viewportId, preset);
  }

  /**
   * Set a custom camera transform for a viewport.
   *
   * @param viewportId - The viewport ID
   * @param transform - The camera transform with position, lookAt, and up vectors
   *
   * @example
   * ```ts
   * bevy.cameras.setTransform('main', {
   *   position: [5, 5, 5],
   *   lookAt: [0, 0, 0],
   *   up: [0, 1, 0]
   * });
   * ```
   */
  async setTransform(viewportId: string, transform: CameraTransform): Promise<void> {
    await setCameraTransform(viewportId, transform);
  }

  /**
   * Get the current transform for a viewport's camera.
   *
   * @param viewportId - The viewport ID
   * @returns Promise resolving to the camera transform, or null if not found
   */
  async getTransform(viewportId: string): Promise<CameraTransform | null> {
    return await getCameraTransform(viewportId);
  }

  /**
   * Set multiple viewports to the same preset at once.
   *
   * @param viewportIds - Array of viewport IDs
   * @param preset - The camera preset to use
   */
  async setPresetBatch(viewportIds: string[], preset: CameraPreset): Promise<void> {
    await Promise.all(viewportIds.map(id => setCameraPreset(id, preset)));
  }

  /**
   * Create a custom camera transform from position and look-at point.
   *
   * @param position - Camera position [x, y, z]
   * @param lookAt - Point to look at [x, y, z]
   * @param up - Up vector (default: [0, 1, 0])
   * @returns A CameraTransform object
   */
  static createTransform(
    position: [number, number, number],
    lookAt: [number, number, number],
    up?: [number, number, number]
  ): CameraTransform {
    return {
      position,
      lookAt,
      up: up ?? [0, 1, 0],
    };
  }
}

/**
 * Manages scene queries for accessing Bevy entities.
 *
 * Provides methods to list and query entities in the Bevy scene.
 */
export class BevySceneManager {
  /**
   * List all named entities in the scene.
   *
   * @returns Promise resolving to list of entities with their IDs and names
   *
   * @example
   * ```ts
   * const entities = await bevy.scene.listNamed();
   * console.log('Found entities:', entities);
   * ```
   */
  async listNamed(): Promise<EntityInfo[]> {
    return await listEntities('named');
  }

  /**
   * List all cameras in the scene.
   *
   * @returns Promise resolving to list of camera entities
   *
   * @example
   * ```ts
   * const cameras = await bevy.scene.listCameras();
   * cameras.forEach(cam => console.log('Camera:', cam.id));
   * ```
   */
  async listCameras(): Promise<EntityInfo[]> {
    return await listEntities('cameras');
  }

  /**
   * List all entities with any filter.
   *
   * @param filter - Filter type: "named", "cameras", or "all"
   * @returns Promise resolving to list of entities
   */
  async list(filter: 'named' | 'cameras' | 'all' = 'named'): Promise<EntityInfo[]> {
    return await listEntities(filter);
  }

  /**
   * Find an entity by name.
   *
   * @param name - The entity name to search for
   * @returns Promise resolving to the entity, or undefined if not found
   */
  async findByName(name: string): Promise<EntityInfo | undefined> {
    const entities = await this.listNamed();
    return entities.find(e => e.name === name);
  }

  /**
   * Get entity by ID from the named entities list.
   *
   * @param id - The entity ID
   * @returns Promise resolving to the entity, or undefined if not found
   */
  async getById(id: string): Promise<EntityInfo | undefined> {
    const entities = await this.list();
    return entities.find(e => e.id === id);
  }
}

// ============================================================================
// Integration Factory
// ============================================================================

/**
 * Result type for the Bevy integration factory.
 */
export interface BevyIntegration {
  /** Viewport manager instance */
  viewports: BevyViewportManager;
  /** Input manager instance */
  input: BevyInputManager;
  /** Mouse input manager instance */
  mouseInput: BevyMouseInputManager;
  /** Camera manager instance */
  cameras: BevyCameraManager;
  /** Scene manager instance */
  scene: BevySceneManager;
  /** Whether Bevy is ready */
  ready: boolean;
}

/**
 * Create a complete Bevy integration with viewport and input management.
 *
 * This is the recommended way to integrate Bevy into your application.
 *
 * @example
 * ```ts
 * import { createBevyIntegration } from 'tauri-plugin-bevy-api';
 *
 * const bevy = await createBevyIntegration();
 *
 * // Register a viewport
 * const canvas = document.getElementById('bevy-canvas');
 * bevy.viewports.registerViewport('main', canvas);
 *
 * // Set camera to isometric view
 * bevy.cameras.setPreset('main', 'isometric');
 *
 * // Enable mouse input for the viewport
 * bevy.mouseInput.attachViewportMouseListeners('main', canvas);
 *
 * // Enable keyboard input
 * bevy.input.attachKeyboardListeners();
 *
 * // Clean up on unmount
 * onUnmount(() => {
 *   bevy.viewports.destroy();
 *   bevy.input.detachKeyboardListeners();
 *   bevy.mouseInput.detachAll();
 * });
 * ```
 *
 * @returns Promise resolving to a BevyIntegration object
 */
export async function createBevyIntegration(): Promise<BevyIntegration> {
  // First, initialize the Bevy runtime
  await initBevy();

  const viewports = new BevyViewportManager();
  await viewports.init();

  const input = new BevyInputManager();
  const mouseInput = new BevyMouseInputManager();
  const cameras = new BevyCameraManager();
  const scene = new BevySceneManager();
  const ready = viewports.isReady;

  return { viewports, input, mouseInput, cameras, scene, ready };
}
