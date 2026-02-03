<script>
  import { onMount, onDestroy } from 'svelte'
  import {
    isBevyReady,
    initBevy,
    setViewport,
    getViewportCount,
    listViewports,
    createBevyIntegration,
  } from 'tauri-plugin-bevy-api'

  let bevy = null
  let ready = false
  let status = 'Initializing...'
  let viewportCount = 0
  let viewportIds = []
  let focusedViewport = 'main'

  // Viewport element references
  let mainViewportRef = null
  let pipViewportRef = null
  let sidebarViewportRef = null
  let bottomViewportRef = null

  onMount(async () => {
    try {
      status = 'Creating Bevy integration...'

      // Use the high-level API that handles everything
      bevy = await createBevyIntegration()

      ready = bevy.ready
      status = ready ? 'Bevy is ready!' : 'Bevy initialized but not ready yet'

      // Register viewports after Bevy is ready
      if (mainViewportRef) {
        bevy.viewports.registerViewport('main', mainViewportRef)
        bevy.mouseInput.attachViewportMouseListeners('main', mainViewportRef)
        // Set main viewport as focused by clicking on it
        mainViewportRef.addEventListener('click', () => {
          focusedViewport = 'main'
          bevy.input.setViewportFocus('main')
        })
      }
      if (pipViewportRef) {
        bevy.viewports.registerViewport('pip', pipViewportRef)
        bevy.mouseInput.attachViewportMouseListeners('pip', pipViewportRef)
        pipViewportRef.addEventListener('click', () => {
          focusedViewport = 'pip'
          bevy.input.setViewportFocus('pip')
        })
      }
      if (sidebarViewportRef) {
        bevy.viewports.registerViewport('sidebar', sidebarViewportRef)
        bevy.mouseInput.attachViewportMouseListeners('sidebar', sidebarViewportRef)
        sidebarViewportRef.addEventListener('click', () => {
          focusedViewport = 'sidebar'
          bevy.input.setViewportFocus('sidebar')
        })
      }
      if (bottomViewportRef) {
        bevy.viewports.registerViewport('bottom', bottomViewportRef)
        bevy.mouseInput.attachViewportMouseListeners('bottom', bottomViewportRef)
        bottomViewportRef.addEventListener('click', () => {
          focusedViewport = 'bottom'
          bevy.input.setViewportFocus('bottom')
        })
      }

      // Attach global keyboard listeners for camera control
      bevy.input.attachKeyboardListeners()

      // Set initial focus to main viewport
      bevy.input.setViewportFocus('main')

      // Update status
      viewportCount = await getViewportCount()
      viewportIds = await listViewports()
      status = `Bevy ready! ${viewportCount} viewports registered.`

    } catch (err) {
      status = `Error: ${err?.message || err?.toString() || 'Unknown error'}`
      console.error('[App] Bevy initialization failed:', err)
    }
  })

  function refreshStatus() {
    isBevyReady().then(isReady => {
      ready = isReady
      status = isReady ? 'Bevy is ready!' : 'Bevy is not ready'
    })
    updateStatus()
  }

  function updateStatus() {
    getViewportCount().then(count => {
      viewportCount = count
    })
    listViewports().then(ids => {
      viewportIds = ids
    })
  }

  // Cleanup on component destroy
  onDestroy(() => {
    if (bevy) {
      bevy.input.detachKeyboardListeners()
      bevy.mouseInput.detachAll()
      bevy.viewports.destroy()
    }
  })
</script>

<main class="container">
  <header>
    <h1>Tauri Bevy Plugin - Multi-Viewport Demo</h1>
    <p class="status">Status: {status}</p>
  </header>

  <div class="controls">
    <button onclick={refreshStatus}>Refresh Status</button>
    <span>Viewports: {viewportCount} | IDs: {viewportIds.join(', ') || 'None'}</span>
  </div>

  <div class="viewport-grid">
    <!-- Main Viewport (Large, center) -->
    <div class="viewport-container main">
      <h3>Main Viewport</h3>
      <div
        bind:this={mainViewportRef}
        class="bevy-viewport main-viewport"
        style="width: 100%; height: 400px; background: transparent;"
      ></div>
    </div>

    <!-- Picture-in-Picture Viewport (Small, top-right) -->
    <div class="viewport-container pip">
      <h3>PIP Viewport</h3>
      <div
        bind:this={pipViewportRef}
        class="bevy-viewport pip-viewport"
        style="width: 200px; height: 150px; background: transparent;"
      ></div>
    </div>

    <!-- Sidebar Viewport -->
    <div class="viewport-container sidebar">
      <h3>Sidebar Viewport</h3>
      <div
        bind:this={sidebarViewportRef}
        class="bevy-viewport sidebar-viewport"
        style="width: 100%; height: 200px; background: transparent;"
      ></div>
    </div>

    <!-- Bottom Viewport -->
    <div class="viewport-container bottom">
      <h3>Bottom Viewport</h3>
      <div
        bind:this={bottomViewportRef}
        class="bevy-viewport bottom-viewport"
        style="width: 100%; height: 150px; background: transparent;"
      ></div>
    </div>
  </div>

  <div class="info">
    <h3>Testing Instructions</h3>
    <ul>
      <li>Each colored box above represents a Bevy camera viewport</li>
      <li>The main viewport shows a rotating cube from the front</li>
      <li>The PIP (Picture-in-Picture) viewport shows a side view</li>
      <li>The sidebar viewport shows an alternative angle</li>
      <li>The bottom viewport shows a top-down view</li>
      <li>Resize the window to see viewports automatically adjust</li>
      <li>This demo supports <strong>dynamic viewport count</strong> - add more anytime!</li>
    </ul>

    <h3>Keyboard Camera Controls</h3>
    <div class="keyboard-controls">
      <div class="control-group">
        <strong>Movement:</strong>
        <span class="key">W</span> Forward
        <span class="key">S</span> Backward
        <span class="key">A</span> Left
        <span class="key">D</span> Right
        <span class="key">Q</span> Down
        <span class="key">E</span> Up
      </div>
      <div class="control-group">
        <strong>Modifiers:</strong>
        <span class="key">Shift</span> Sprint (3x speed)
      </div>
      <div class="control-group">
        <strong>Rotation:</strong>
        Left-click + Drag in viewport
      </div>
      <div class="control-group">
        <strong>Focus:</strong>
        Click a viewport to give it keyboard focus
        <br><em>Current focus: <span class="focus-indicator">{focusedViewport}</span></em>
      </div>
    </div>
  </div>
</main>

<style>
  :global(body) {
    background: transparent;
    margin: 0;
    padding: 0;
  }

  :global(html) {
    background: transparent;
  }

  main {
    background: transparent;
  }

  .container {
    max-width: 1200px;
    margin: 0 auto;
    padding: 20px;
    font-family: system-ui, -apple-system, sans-serif;
    color: #eee;
  }

  header {
    text-align: center;
    margin-bottom: 20px;
  }

  h1 {
    font-size: 24px;
    margin: 0 0 10px 0;
  }

  .status {
    font-size: 14px;
    color: #4ade80;
    background: rgba(0, 0, 0, 0.3);
    padding: 8px 16px;
    border-radius: 4px;
    display: inline-block;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 15px;
    padding: 15px;
    background: rgba(255, 255, 255, 0.05);
    border-radius: 8px;
    margin-bottom: 20px;
  }

  button {
    background: #3b82f6;
    color: white;
    border: none;
    padding: 8px 16px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 14px;
  }

  button:hover {
    background: #2563eb;
  }

  .viewport-grid {
    display: grid;
    grid-template-columns: 1fr 220px;
    grid-template-rows: auto auto auto;
    gap: 20px;
    margin-bottom: 20px;
  }

  .viewport-container.main {
    grid-column: 1;
    grid-row: 1 / 3;
  }

  .viewport-container.pip {
    grid-column: 2;
    grid-row: 1;
  }

  .viewport-container.sidebar {
    grid-column: 2;
    grid-row: 2;
  }

  .viewport-container.bottom {
    grid-column: 1 / 3;
    grid-row: 3;
  }

  .viewport-container h3 {
    margin: 0 0 10px 0;
    font-size: 16px;
    color: #94a3b8;
  }

  .bevy-viewport {
    border: 2px solid #334155;
    border-radius: 8px;
    overflow: hidden;
    background: transparent;
    position: relative;
  }

  .info {
    background: rgba(255, 255, 255, 0.05);
    padding: 20px;
    border-radius: 8px;
  }

  .info h3 {
    margin: 0 0 10px 0;
    font-size: 16px;
  }

  .info ul {
    margin: 0;
    padding-left: 20px;
  }

  .info li {
    margin: 5px 0;
    font-size: 14px;
    color: #94a3b8;
  }

  .keyboard-controls {
    margin-top: 15px;
    padding-top: 15px;
    border-top: 1px solid #334155;
  }

  .control-group {
    margin: 10px 0;
    font-size: 14px;
    color: #94a3b8;
  }

  .key {
    display: inline-block;
    background: #1e293b;
    border: 1px solid #475569;
    border-radius: 4px;
    padding: 2px 8px;
    margin: 0 4px;
    font-family: monospace;
    font-size: 12px;
    color: #f1f5f9;
    min-width: 24px;
    text-align: center;
  }

  .focus-indicator {
    color: #4ade80;
    font-weight: bold;
    font-family: monospace;
  }
</style>
