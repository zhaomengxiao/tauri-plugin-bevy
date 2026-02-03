# Tauri Plugin Bevy 用户手册

> 面向所有用户的完整指南 - 从入门到精通

**目录**

- [快速开始](#快速开始)
  - [什么是 Tauri Plugin Bevy？](#什么是-tauri-plugin-bevy)
  - [核心特性](#核心特性)
  - [⚠️ 关键：透明度配置](#️⚠️-关键透明度配置) ⭐ 重要！
  - [5 分钟快速上手](#5-分钟快速上手)
  - [第一个 3D 视口](#第一个-3d-视口)
- [安装指南](#安装指南)
  - [系统要求](#系统要求)
  - [安装步骤](#安装步骤)
  - [⚠️ 关键配置：窗口透明度](#️⚠️-关键配置窗口透明度) ⭐ 重要！
  - [配置权限](#配置权限)
  - [验证安装](#验证安装)
- [核心概念](#核心概念)
  - [多视口渲染原理](#多视口渲染原理)
  - [归一化坐标系统](#归一化坐标系统)
  - [窗口集成机制](#窗口集成机制)
  - [帧控制循环](#帧控制循环)
- [API 参考](#api-参考)
  - [低级命令 API](#低级命令-api)
  - [高级 API - BevyViewportManager](#高级-api---bevyviewportmanager)
  - [高级 API - BevyInputManager](#高级-api---bevyinputmanager)
  - [高级 API - BevyMouseInputManager](#高级-api---bevymouseinputmanager)
  - [高级 API - BevyCameraManager](#高级-api---bevycameramanager) ⭐ NEW
  - [高级 API - BevySceneManager](#高级-api---bevyscenemanager) ⭐ NEW
  - [集成工厂 - createBevyIntegration](#集成工厂---createbevyintegration)
  - [类型定义](#类型定义)
- [使用示例](#使用示例)
  - [示例 1：基础单视口](#示例-1基础单视口)
  - [示例 2：多视口布局](#示例-2多视口布局)
  - [示例 3：动态视口管理](#示例-3动态视口管理)
  - [示例 4：键盘输入控制](#示例-4键盘输入控制)
  - [示例 5：键盘控制相机](#示例-5键盘控制相机) ⭐ NEW
  - [示例 6：自定义相机配置](#示例-6自定义相机配置)
  - [示例 7：相机管理 API](#示例-7相机管理-api) ⭐ NEW
  - [示例 8：场景查询](#示例-8场景查询) ⭐ NEW
- [配置选项](#配置选项)
  - [BevyPluginOptions](#bevypluginoptions)
  - [性能优化设置](#性能优化设置)
  - [相机预设](#相机预设)
  - [窗口同步配置](#窗口同步配置)
- [故障排除](#故障排除)
  - [常见问题](#常见问题)
  - [调试技巧](#调试技巧)
  - [性能问题](#性能问题)
  - [平台特定问题](#平台特定问题)
- [高级主题](#高级主题)
  - [自定义 Bevy 应用](#自定义-bevy-应用)
  - [扩展插件](#扩展插件)
  - [贡献指南](#贡献指南)
  - [性能最佳实践](#性能最佳实践)

---

## 快速开始

### 什么是 Tauri Plugin Bevy？

**Tauri Plugin Bevy** 是一个强大的插件，它将 [Bevy 游戏引擎](https://bevyengine.org/) 的 3D 渲染能力集成到 [Tauri](https://tauri.app/) 桌面应用中。

**关键能力：**
- ✅ 在单个 Tauri 窗口中渲染多个独立的 3D 视口
- ✅ 将 3D 内容渲染到任意 DOM 元素（div、canvas 等）
- ✅ 使用归一化坐标系统，实现 DPI 独立
- ✅ 自动窗口大小同步和响应式布局
- ✅ 键盘输入转发到 Bevy 引擎
- ✅ 高级 TypeScript API，简化集成

**典型应用场景：**
- 3D 编辑器和可视化工具
- 游戏编辑器和关卡编辑器
- 数据可视化应用
- 3D 模型查看器
- 科学可视化
- 交互式教程和演示

### 核心特性

#### 1. 多视口渲染
在同一个窗口中创建多个独立的 3D 视口，每个视口可以有不同的：
- 相机角度
- 渲染内容
- 视口大小和位置

#### 2. 外部帧控制
Bevy 的渲染循环由插件外部控制，通过 `requestAnimationFrame` 驱动，确保：
- 与浏览器渲染循环同步
- 平滑的动画和更新
- 可控的帧率

#### 3. Tauri 窗口集成
- 直接使用现有的 Tauri 窗口
- 无需创建额外的 Bevy 窗口
- 自动窗口大小同步
- 支持窗口调整大小事件

#### 4. 归一化坐标系统
视口位置使用 0-1 范围的归一化坐标：
```typescript
// 全屏视口
{ x: 0, y: 0, width: 1, height: 1 }

// 左上四分之一
{ x: 0, y: 0, width: 0.5, height: 0.5 }

// 右半边
{ x: 0.5, y: 0, width: 0.5, height: 1 }
```

#### 5. 自动相机创建
插件会自动为新注册的视口创建相机，支持：
- 多个预设相机角度（前视图、顶视图、侧视图等）
- 自定义相机配置
- 运行时动态添加视口

#### 6. 高级 TypeScript API
提供简洁的面向对象 API：
```typescript
import { createBevyIntegration } from 'tauri-plugin-bevy-api'

const bevy = await createBevyIntegration()

// 自动跟踪视口
bevy.viewports.registerViewport('main', canvasElement)

// 启用键盘输入
bevy.input.attachKeyboardListeners()

// 启用鼠标输入（每个视口都需要）⭐ NEW
bevy.mouseInput.attachViewportMouseListeners('main', canvasElement)
```

### ⚠️ 关键：透明度配置

**在使用插件之前，必须配置窗口透明度，否则看不到 Bevy 渲染的 3D 内容！**

Bevy 渲染到 Tauri 窗口的**后层**，前端 HTML/CSS 渲染到**前层**。如果前端有背景色，会完全遮挡 Bevy 的渲染内容。

**快速配置（3 个必须步骤）：**

1. **Tauri 配置** (`src-tauri/tauri.conf.json`)：
```json
{ "app": { "windows": [{ "transparent": true }] } }
```

2. **全局 CSS** (`src/style.css`)：
```css
html, body, #app { background: transparent; }
```

3. **视口元素**：
```html
<div class="bevy-viewport" style="background: transparent;"></div>
```

📖 **详细说明和故障排除**：参见 [安装指南 - 窗口透明度配置](#️⚠️-关键配置窗口透明度)

---

### 5 分钟快速上手

#### 第一步：安装插件

```bash
# 在你的 Tauri 项目中
npm install tauri-plugin-bevy-api
# 或
pnpm add tauri-plugin-bevy-api
```

在 `src-tauri/Cargo.toml` 中添加：
```toml
[dependencies]
tauri-plugin-bevy = "0.1.0"
```

#### 第二步：注册插件

在 `src-tauri/src/main.rs` 或 `src-tauri/src/lib.rs` 中：
```rust
use tauri_plugin_bevy::init;

fn main() {
    tauri::Builder::default()
        .plugin(init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

#### 第三步：配置权限

在 `src-tauri/capabilities/default.json` 中：
```json
{
  "identifier": "default",
  "description": "Default capabilities",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "bevy:default"
  ]
}
```

#### 第四步：在 UI 中使用

在你的前端代码中：
```svelte
<script>
  import { onMount } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  let bevy = null
  let canvasRef = null

  onMount(async () => {
    // 创建 Bevy 集成
    bevy = await createBevyIntegration()

    // 注册视口
    bevy.viewports.registerViewport('main', canvasRef)

    // 启用鼠标交互（hover、click、drag）⭐ IMPORTANT
    bevy.mouseInput.attachViewportMouseListeners('main', canvasRef)
  })

  // 清理时移除监听器
  $: if (bevy) {
    return () => {
      bevy.mouseInput.detachAll()
      bevy.viewports.destroy()
    }
  }
</script>

<div bind:this={canvasRef} class="bevy-canvas"></div>

<style>
  .bevy-canvas {
    width: 100%;
    height: 100%;
    background: #1a1a1a;
  }
</style>
```

**完成！** 现在你应该看到一个旋转的 3D 立方体在你的应用中渲染。

### 第一个 3D 视口

让我们创建一个更完整的示例：

```svelte
<script>
  import { onMount } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  let bevy = null
  let mainViewport = null
  let ready = false

  onMount(async () => {
    try {
      // 创建集成
      bevy = await createBevyIntegration()

      // 等待 Bevy 准备就绪
      ready = bevy.ready

      // 注册主视口
      bevy.viewports.registerViewport('main', mainViewport)

      // 可选：启用键盘输入
      bevy.input.attachKeyboardListeners(
        (event) => console.log('Key down:', event.code),
        (event) => console.log('Key up:', event.code)
      )

      console.log('Bevy initialized successfully!')
      console.log('Viewport count:', bevy.viewports.count)
    } catch (error) {
      console.error('Failed to initialize Bevy:', error)
    }

    // 清理
    return () => {
      if (bevy) {
        bevy.viewports.destroy()
        bevy.input.detachKeyboardListeners()
      }
    }
  })
</script>

<div class="container">
  <div class="header">
    <h1>My First Bevy Viewport</h1>
    {#if ready}
      <span class="badge ready">✓ Ready</span>
    {:else}
      <span class="badge loading">Loading...</span>
    {/if}
  </div>

  <div bind:this={mainViewport} class="bevy-viewport"></div>

  <div class="controls">
    <button
      on:click={() => bevy?.viewports.hasViewport('main')}>
      Check Viewport
    </button>
  </div>
</div>

<style>
  .container {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 1rem;
    gap: 1rem;
  }

  .header {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .badge {
    padding: 0.25rem 0.75rem;
    border-radius: 999px;
    font-size: 0.875rem;
    font-weight: 500;
  }

  .badge.ready {
    background: #10b981;
    color: white;
  }

  .badge.loading {
    background: #f59e0b;
    color: white;
  }

  .bevy-viewport {
    flex: 1;
    background: #0f172a;
    border-radius: 0.5rem;
    overflow: hidden;
  }

  .controls {
    display: flex;
    gap: 0.5rem;
  }

  button {
    padding: 0.5rem 1rem;
    background: #3b82f6;
    color: white;
    border: none;
    border-radius: 0.375rem;
    cursor: pointer;
  }

  button:hover {
    background: #2563eb;
  }
</style>
```

**预期结果：**
- ✓ 深色背景的 3D 视口
- ✓ 旋转的 3D 立方体
- ✓ "Ready" 状态指示器
- ✓ 控制按钮可以检查视口状态

---

## 安装指南

### 系统要求

#### 开发环境
- **Node.js**: 16.x 或更高版本
- **pnpm** 或 **npm**: 最新稳定版
- **Rust**: 1.70.0 或更高版本
- **Tauri**: 2.0 或更高版本

#### 支持的平台
- ✅ **Windows**: Windows 10 或更高
- ✅ **macOS**: macOS 10.15 (Catalina) 或更高
- ✅ **Linux**: 主流发行版（Ubuntu、Fedora 等）
- ⚠️ **移动平台**: iOS 和 Android（实验性支持）

#### 硬件要求
- 支持 OpenGL 3.2+ 或 Vulkan 的显卡
- 至少 2GB RAM（推荐 4GB+）
- 100MB 可用磁盘空间

### 安装步骤

#### 1. 创建新的 Tauri 项目（如果还没有）

```bash
# 使用 Tauri CLI 创建项目
npm create tauri-app@latest

# 或手动创建
mkdir my-bevy-app
cd my-bevy-app
npm init
npm install @tauri-apps/api
npm install -D @tauri-apps/cli
```

#### 2. 安装插件

**方式 A：从 npm 安装（推荐）**
```bash
npm install tauri-plugin-bevy-api
# 或
pnpm add tauri-plugin-bevy-api
```

**方式 B：从本地路径安装（开发模式）**
```bash
# 假设插件在 ../tauri-plugin-bevy
npm install ../tauri-plugin-bevy
# 或
pnpm add file:../tauri-plugin-bevy
```

#### 3. 添加 Rust 依赖

编辑 `src-tauri/Cargo.toml`：

```toml
[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-bevy = "0.1.0"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

**注意**: 版本号可能根据实际发布版本调整。

#### 4. 注册插件

编辑 `src-tauri/src/main.rs` 或 `src-tauri/src/lib.rs`：

```rust
// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri_plugin_bevy::init;

fn main() {
    tauri::Builder::default()
        .plugin(init())
        .invoke_handler(tauri::generate_handler![])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

#### 5. ⚠️ 关键配置：窗口透明度

**重要**：Bevy 的渲染需要在透明窗口上显示，否则你看不到 3D 内容！

##### 必须配置的 4 个位置：

**1. Tauri 窗口配置** (`src-tauri/tauri.conf.json`)

```json
{
  "app": {
    "windows": [
      {
        "transparent": true,  // ← 必须！
        "width": 800,
        "height": 600
      }
    ]
  }
}
```

**2. 全局 CSS** (`src/style.css` 或全局样式文件)

```css
:root {
  background-color: transparent;  /* ← 必须！ */
}

html,
body,
#app {
  background: transparent;  /* ← 必须！ */
}
```

**3. 组件级样式** (Svelte/Vue/React 组件)

```svelte
<style>
  :global(body) {
    background: transparent;  /* ← 必须！ */
  }

  :global(html) {
    background: transparent;  /* ← 必须！ */
  }

  main {
    background: transparent;  /* ← 必须！ */
  }
</style>
```

**4. 视口元素** (每个 Bevy 视口容器)

```svelte
<div
  bind:this={viewportRef}
  class="bevy-viewport"
  style="background: transparent;"  /* ← 必须！ */
></div>
```

或使用 CSS 类：

```css
.bevy-viewport {
  background: transparent;  /* ← 必须！ */
}
```

##### 为什么需要透明？

Bevy 渲染到 Tauri 窗口的**后层**，而前端 HTML/CSS 渲染到**前层**。如果前端有背景色，会挡住 Bevy 的渲染内容。

**渲染层级**：
```
┌─────────────────────────────┐
│   前端 HTML/CSS (前层)      │ ← 必须透明！
│   - 如果有背景色 → 看不到Bevy│
├─────────────────────────────┤
│   Bevy 3D 渲染 (后层)       │ ← 在这里渲染
│   - 相机、灯光、3D 对象     │
└─────────────────────────────┘
```

##### 快速检查清单

- [ ] `tauri.conf.json` 中设置了 `"transparent": true`
- [ ] 全局 CSS 中 `html, body, #app` 背景透明
- [ ] 组件样式中 `:global(body)` 背景透明
- [ ] 每个 `.bevy-viewport` 元素背景透明
- [ ] 运行应用后能看到 3D 内容（而不是黑屏或白色背景）

##### 故障排除

**问题**：看不到 3D 内容，只能看到前端 UI

**解决**：
1. 检查浏览器 DevTools，确认元素样式 `background: transparent`
2. 确认 `tauri.conf.json` 中 `transparent: true`
3. 尝试临时设置所有元素 `background: transparent !important`

**问题**：窗口背景是黑色或白色，但看不到 3D

**解决**：这可能是 Bevy 尚未初始化，等待 `bevy-ready` 事件后再注册视口

---

#### 6. 配置权限

Tauri 2.x 使用能力系统（Capabilities）来管理权限。

**方式 A：使用默认权限（推荐）**

编辑 `src-tauri/capabilities/default.json`：

```json
{
  "identifier": "default",
  "description": "Default capabilities for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:allow-inner-size",
    "core:window:allow-on-resized",
    "bevy:default"
  ]
}
```

**方式 B：细粒度权限控制**

如果你只需要特定功能，可以只添加必要的权限：

```json
{
  "identifier": "default",
  "description": "Custom capabilities",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:allow-inner-size",
    "core:window:allow-on-resized",
    "bevy:allow-init-bevy",
    "bevy:allow-is-bevy-ready",
    "bevy:allow-set-viewport",
    "bevy:allow-set-viewports-batch",
    "bevy:allow-update-frame",
    "bevy:allow-sync-window-size"
  ]
}
```

#### 6. 重新生成类型定义

安装插件后，重新生成 TypeScript 类型定义：

```bash
# 在项目根目录
cd src-tauri
pnpm install
# 或
npm install
```

### 验证安装

#### 步骤 1：检查 Rust 编译

```bash
cd src-tauri
cargo check
```

**预期输出**:
```
    Checking bevy-app v0.13.0
    Checking tauri-plugin-bevy v0.1.0
    Checking my-bevy-app v0.1.0
    Finished dev [unoptimized + debuginfo] target(s) in X.XXs
```

#### 步骤 2：检查 TypeScript 类型

在你的前端代码中：

```typescript
import { isBevyReady, initBevy, setViewport } from 'tauri-plugin-bevy-api'

// TypeScript 应该能识别这些函数并提供类型提示
const ready: Promise<boolean> = isBevyReady()
```

#### 步骤 3：运行示例应用

```bash
# 在项目根目录
npm run tauri dev
# 或
pnpm tauri dev
```

**预期结果**:
- 应用成功启动
- 没有 "Command not found" 或 "not allowed" 错误
- 可以正常导入和使用插件 API

#### 步骤 4：测试基本功能

在浏览器控制台中（F12）：

```javascript
import { isBevyReady, initBevy } from 'tauri-plugin-bevy-api'

// 测试 1: 检查 Bevy 是否已准备
isBevyReady().then(ready => console.log('Bevy ready:', ready))

// 测试 2: 初始化 Bevy
initBevy().then(() => console.log('Bevy initialized!'))
```

### 故障排除

#### 问题：`"Command not found" 或 "not allowed" 错误`

**原因**: 权限未正确配置

**解决方案**:
1. 检查 `src-tauri/capabilities/default.json` 是否包含正确的权限
2. 重新运行 `npm install` 或 `pnpm install` 重新生成架构
3. 确保窗口标识符（`"windows": ["main"]`）匹配你的窗口名称

#### 问题：TypeScript 类型错误

**原因**: 类型定义未生成

**解决方案**:
```bash
cd src-tauri
pnpm install
# 或
npm install
```

#### 问题：Cargo 依赖冲突

**原因**: 版本不兼容

**解决方案**:
```bash
# 更新 Cargo
cargo update

# 清理并重新构建
cargo clean
cargo build
```

#### 问题：插件初始化失败

**原因**: 主窗口不存在或在初始化前调用

**解决方案**:
确保在 `onMount` 或 `useEffect` 中初始化：
```svelte
<script>
  import { onMount } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  onMount(async () => {
    const bevy = await createBevyIntegration()
    // 现在 Bevy 已初始化
  })
</script>
```

---

## 核心概念

### 多视口渲染原理

#### 什么是多视口渲染？

多视口渲染允许在同一个渲染表面上创建多个独立的渲染区域，每个区域：
- 有自己独立的相机
- 可以渲染不同的场景或场景的不同角度
- 有独立的位置和大小

**在 Tauri Plugin Bevy 中的实现：**

```
┌─────────────────────────────────────────────────────┐
│                  Tauri Window                        │
├─────────────────┬───────────────────┬───────────────┤
│   Viewport 1    │    Viewport 2     │   Viewport 3  │
│   (Main View)   │    (PIP View)     │  (Sidebar)    │
│                 │                   │               │
│   ┌─────────┐   │    ┌─────────┐    │    ┌─────┐   │
│   │         │   │    │         │    │    │     │   │
│   │ Camera 1│   │    │ Camera 2│    │    │Cam 3│   │
│   │         │   │    │         │    │    │     │   │
│   └─────────┘   │    └─────────┘    │    └─────┘   │
└─────────────────┴───────────────────┴───────────────┘
```

#### 架构层次

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend Layer                      │
│  (DOM Elements - div, canvas, etc.)                    │
└──────────────────────┬──────────────────────────────────┘
                       │ BevyViewportManager tracks
                       │ DOM element positions
                       ↓
┌─────────────────────────────────────────────────────────┐
│                  Plugin Layer (Rust)                    │
│  - ViewportRegistry (stores normalized coords)          │
│  - Command handlers (init_bevy, set_viewport, etc.)     │
└──────────────────────┬──────────────────────────────────┘
                       │ Updates viewport registry
                       ↓
┌─────────────────────────────────────────────────────────┐
│                   Bevy Runtime Layer                    │
│  - Bevy App with multiple cameras                       │
│  - Each camera has ViewportId component                 │
│  - update_viewport system updates camera viewports      │
└──────────────────────┬──────────────────────────────────┘
                       │ Renders to
                       ↓
┌─────────────────────────────────────────────────────────┐
│                  Rendering Surface                      │
│  - Single render target (Tauri window)                  │
│  - Multiple viewport rectangles                         │
└─────────────────────────────────────────────────────────┘
```

#### 数据流

```
1. Frontend registers viewport:
   ┌─────────────┐
   │ DOM Element │
   └──────┬──────┘
          │ registerViewport('main', element)
          ↓
   ┌──────────────────┐
   │ ViewportManager  │
   └──────┬───────────┘
          │ setViewport({id, x, y, width, height})
          ↓
   ┌──────────────────┐
   │ Plugin Commands  │
   └──────┬───────────┘
          │ IPC call
          ↓
   ┌────────────────────┐
   │ ViewportRegistry   │
   │ (Rust)             │
   └──────┬─────────────┘
          │ Stores normalized coords
          ↓
   ┌────────────────────┐
   │ Bevy update_viewport│
   │ system             │
   └──────┬─────────────┘
          │ Updates camera viewport
          ↓
   ┌────────────────────┐
   │ Camera renders to  │
   │ viewport rectangle │
   └────────────────────┘
```

#### 关键组件

**ViewportRegistry (Rust)**
```rust
#[derive(Resource, Default)]
pub struct ViewportRegistry {
    pub viewports: HashMap<String, Arc<Mutex<ViewportData>>>,
}

pub struct ViewportData {
    pub x: f32,      // Normalized X (0-1)
    pub y: f32,      // Normalized Y (0-1)
    pub width: f32,  // Normalized width (0-1)
    pub height: f32, // Normalized height (0-1)
}
```

**ViewportId Component (Bevy)**
```rust
#[derive(Component, Clone, Debug)]
pub struct ViewportId(pub String);
```

**EditorCamera Marker (Bevy)**
```rust
#[derive(Component)]
pub struct EditorCamera;
```

#### 更新系统

每个帧，`update_viewport` 系统：
1. 遍历所有带有 `EditorCamera` 和 `ViewportId` 的相机
2. 从 `ViewportRegistry` 查找视口数据
3. 将归一化坐标转换为物理像素坐标
4. 更新相机的视口矩形

```rust
fn update_viewport(
    windows: Query<&Window>,
    mut cameras: Query<(&mut Camera, &ViewportId)>,
    registry: Res<ViewportRegistry>,
) {
    let window = windows.single();
    let physical_width = window.resolution.physical_width();
    let physical_height = window.resolution.physical_height();

    for (mut camera, viewport_id) in cameras.iter_mut() {
        if let Some(data) = registry.viewports.get(&viewport_id.0) {
            let data = data.lock().unwrap();

            // Convert normalized to physical
            let x = (data.x * physical_width as f32) as u32;
            let y = (data.y * physical_height as f32) as u32;
            let width = (data.width * physical_width as f32) as u32;
            let height = (data.height * physical_height as f32) as u32;

            // Update camera viewport
            camera.viewport = Some(Viewport {
                physical_position: UVec2::new(x, y),
                physical_size: UVec2::new(width, height),
                ..default()
            });
        }
    }
}
```

### 归一化坐标系统

#### 为什么使用归一化坐标？

**问题**: 不同的屏幕有不同的 DPI 和分辨率

**解决方案**: 使用 0-1 范围的归一化坐标，独立于实际像素值

#### 归一化坐标

```
(0, 0) ────────────────── (1, 0)
   │                        │
   │                        │
   │      Tauri Window      │
   │                        │
   │                        │
(0, 1) ────────────────── (1, 1)
```

**示例**:
```typescript
// 全屏
{ x: 0, y: 0, width: 1, height: 1 }

// 左上角 1/4
{ x: 0, y: 0, width: 0.5, height: 0.5 }

// 右上角 1/4
{ x: 0.5, y: 0, width: 0.5, height: 0.5 }

// 屏幕中央 50%
{ x: 0.25, y: 0.25, width: 0.5, height: 0.5 }
```

#### 坐标系统对照表

| 上下文 | API | 单位 | 示例 |
|--------|-----|------|------|
| **视口注册表** | `ViewportConfig` | 归一化 (0-1) | `{x: 0.5, y: 0, width: 0.5, height: 1}` |
| **Tauri 窗口** | `window.innerSize()` | 物理像素 | `{width: 1920, height: 1080}` |
| **Bevy 分辨率** | `WindowResolution::new()` | 物理像素 (u32) | `WindowResolution::new(1920, 1080)` |
| **相机视口** | `Viewport::physical_position/size` | 物理像素 | `{x: 960, y: 0, width: 960, height: 1080}` |

#### 转换公式

```rust
// 归一化 → 物理像素
physical_x = (normalized_x * physical_width) as u32
physical_y = (normalized_y * physical_height) as u32
physical_width = (normalized_width * physical_width) as u32
physical_height = (normalized_height * physical_height) as u32
```

**示例计算**:
```
窗口大小: 1920 x 1080
归一化视口: {x: 0.25, y: 0.25, width: 0.5, height: 0.5}

物理坐标:
x = 0.25 * 1920 = 480
y = 0.25 * 1080 = 270
width = 0.5 * 1920 = 960
height = 0.5 * 1080 = 540

结果: {x: 480, y: 270, width: 960, height: 540}
```

### 窗口集成机制

#### 架构概述

```
┌─────────────────────────────────────────────────────┐
│              Tauri Application                      │
│                                                      │
│  ┌──────────────────────────────────────────────┐  │
│  │         Webview (Frontend)                   │  │
│  │  - HTML/CSS/JavaScript                       │  │
│  │  - DOM Elements                              │  │
│  └───────────────┬──────────────────────────────┘  │
│                  │ IPC Commands                     │
└──────────────────┼─────────────────────────────────┘
                   │
    ┌──────────────┴──────────────┐
    │                             │
    ↓                             ↓
┌──────────────┐          ┌──────────────┐
│   Plugin     │          │   Bevy       │
│  (Commands)  │─────────→│  (Runtime)   │
└──────────────┘          └──────┬───────┘
                                 │
                                 ↓
                        ┌──────────────────┐
                        │ Tauri Window     │
                        │ (Surface)        │
                        └──────────────────┘
```

#### 关键机制

**1. 窗口句柄替换**

Bevy 默认创建自己的窗口，但我们需要使用 Tauri 的窗口：

```rust
// 在 Bevy 初始化时
fn replace_window_handle(
    mut windows: Query<&mut Window>,
    tauri_window: NonSend<TauriWindow>,
) {
    let mut bevy_window = windows.single_mut();

    // 获取 Tauri 窗口句柄
    let raw_handle = tauri_window.get_raw_handle();

    // 替换 Bevy 的窗口句柄
    bevy_window.handle = raw_handle;

    // 同步窗口分辨率
    let tauri_size = tauri_window.inner_size();
    bevy_window.resolution =
        WindowResolution::new(tauri_size.width, tauri_size.height);
}
```

**2. 主窗口配置**

Bevy 配置为不创建主窗口：

```rust
// 在创建 Bevy App 时
App::new()
    .add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Hidden".to_string(),
            resolution: WindowResolution::new(1, 1),
            ..default()
        }),
        ..default()
    }))
    // ...
```

**3. 窗口大小同步**

当 Tauri 窗口调整大小时：

```typescript
// 前端监听调整大小事件
const tauriWindow = getCurrentWindow()
await tauriWindow.onResized(async () => {
  // 同步窗口大小到 Bevy
  await syncWindowSize()

  // 更新所有视口
  bevy.viewports.scheduleUpdate()
})
```

```rust
// Rust 后端
#[command]
pub(crate) async fn sync_window_size<R: Runtime>(
    app: AppHandle<R>,
    width: u32,
    height: u32,
) -> Result<()> {
    let bevy = app.bevy();
    bevy.runtime().lock().unwrap()
        .as_mut()
        .unwrap()
        .handle_window_event(WindowEvent::Resized(PhysicalSize { width, height }))?;
    Ok(())
}
```

### 帧控制循环

#### 为什么需要外部控制？

Bevy 默认在内部管理渲染循环，但在 Tauri 插件中：
- 需要与浏览器的 `requestAnimationFrame` 同步
- 需要在前端控制渲染时机
- 需要避免阻塞主线程

#### 渲染循环流程

```
┌─────────────────────────────────────────────────────────┐
│                  Frontend (Browser)                     │
│                                                          │
│  requestAnimationFrame                                  │
│       │                                                  │
│       ↓                                                  │
│  ┌─────────────┐                                        │
│  │updateFrame()│──── IPC call ──────→                  │
│  └─────────────┘                                        │
│                                                          │
└──────────────────────────────────────────────────────────┘
                                                          │
                                                          ↓
┌─────────────────────────────────────────────────────────┐
│                   Rust Backend                          │
│                                                          │
│  #[command] async fn update_frame() {                   │
│      bevy.update_without_sleep()                        │
│  }                                                       │
│       │                                                  │
│       ↓                                                  │
│  ┌────────────────────────────────────────┐             │
│  │         BevyRuntime                    │             │
│  │  ┌──────────────────────────────────┐ │             │
│  │  │  Bevy App                         │ │             │
│  │  │  - Update all systems             │ │             │
│  │  │  - Run schedule                   │ │             │
│  │  │  - Render frame                   │ │             │
│  │  └──────────────────────────────────┘ │             │
│  └────────────────────────────────────────┘             │
│       │                                                  │
│       ↓                                                  │
│  Return frame_number                                    │
│                                                          │
└──────────────────────────────────────────────────────────┘
```

#### BevyViewportManager 的帧循环

```typescript
private startFrameLoop(): void {
    let isRunning = true;
    let consecutiveErrors = 0;
    const MAX_CONSECUTIVE_ERRORS = 10;

    const loop = async () => {
        if (!isRunning) return;

        try {
            // 调用更新帧命令
            await updateFrame();
            consecutiveErrors = 0; // 重置错误计数
        } catch (e) {
            consecutiveErrors++;
            console.error(`Frame update error (${consecutiveErrors}/${MAX_CONSECUTIVE_ERRORS}):`, e);

            // 连续错误太多时停止循环
            if (consecutiveErrors >= MAX_CONSECUTIVE_ERRORS) {
                console.error('Too many consecutive errors, stopping frame loop');
                return;
            }
        }

        // 调度下一帧
        this.frameLoopId = requestAnimationFrame(loop);
    };

    this.frameLoopId = requestAnimationFrame(loop);
}
```

#### 性能考虑

**1. 错误恢复**
- 最多允许连续 10 个错误
- 避免无限循环导致的应用卡死

**2. 帧率控制**
- 使用 `requestAnimationFrame` 与浏览器同步
- 自动适应显示器刷新率（60Hz、120Hz 等）

**3. IPC 优化**
- 每帧一次 IPC 调用（`updateFrame`）
- 批量视口更新（`setViewportsBatch`）

**4. 线程安全**
- 所有 Bevy 操作在主线程执行
- 使用 `Arc<Mutex<>>` 保护共享状态

---

## API 参考

本节提供完整的 API 参考，包括所有可用的函数、类和类型定义。

### 低级命令 API

低级 API 提供对 Tauri 命令的直接访问，适合需要精细控制的场景。

#### `isBevyReady()`

查询 Bevy 运行时是否已初始化并准备就绪。

**签名**:
```typescript
function isBevyReady(): Promise<boolean>
```

**返回值**:
- `Promise<boolean>` - `true` 如果 Bevy 已准备就绪，否则 `false`

**示例**:
```typescript
import { isBevyReady } from 'tauri-plugin-bevy-api'

const ready = await isBevyReady()
if (ready) {
  console.log('Bevy is ready!')
} else {
  console.log('Bevy is not initialized yet')
}
```

**注意事项**:
- 在调用其他 API 之前检查此状态
- 可以监听 `bevy-ready` 事件而不是轮询

---

#### `initBevy()`

初始化 Bevy 运行时。必须在使用任何 Bevy 功能之前调用。

**签名**:
```typescript
function initBevy(): Promise<void>
```

**返回值**:
- `Promise<void>` - 初始化完成时 resolve

**示例**:
```typescript
import { initBevy, isBevyReady } from 'tauri-plugin-bevy-api'

// 初始化 Bevy
await initBevy()

// 验证初始化
const ready = await isBevyReady()
console.log('Ready:', ready)
```

**注意事项**:
- 只需调用一次，重复调用不会产生副作用
- 需要主窗口已创建
- 初始化是异步的，监听 `bevy-ready` 事件以确认完成

---

#### `updateFrame()`

驱动 Bevy 渲染循环，更新一帧。通常由 `BevyViewportManager` 自动调用。

**签名**:
```typescript
function updateFrame(): Promise<number>
```

**返回值**:
- `Promise<number>` - 当前帧号

**示例**:
```typescript
import { updateFrame } from 'tauri-plugin-bevy-api'

// 手动驱动帧循环
const frameNumber = await updateFrame()
console.log('Frame:', frameNumber)
```

**注意事项**:
- 大多数情况下不需要手动调用
- `BevyViewportManager` 会自动管理帧循环
- 手动调用可用于自定义渲染时序

---

#### `setViewport(config)`

更新单个相机视口的配置。

**签名**:
```typescript
function setViewport(config: ViewportConfig): Promise<void>
```

**参数**:
- `config: ViewportConfig` - 视口配置对象

**返回值**:
- `Promise<void>` - 更新完成时 resolve

**示例**:
```typescript
import { setViewport } from 'tauri-plugin-bevy-api'

// 设置全屏视口
await setViewport({
  id: 'main',
  x: 0,
  y: 0,
  width: 1,
  height: 1
})

// 设置右上角四分之一视口
await setViewport({
  id: 'pip',
  x: 0.5,
  y: 0,
  width: 0.5,
  height: 0.5
})
```

**注意事项**:
- 坐标使用归一化值（0-1）
- 如果视口不存在，会自动创建相机
- 对于多个视口更新，使用 `setViewportsBatch` 更高效

---

#### `setViewportsBatch(batch)`

批量更新多个视口配置，比多次调用 `setViewport` 更高效。

**签名**:
```typescript
function setViewportsBatch(configs: ViewportConfig[]): Promise<void>
```

**参数**:
- `configs: ViewportConfig[]` - 视口配置数组

**返回值**:
- `Promise<void>` - 所有更新完成时 resolve

**示例**:
```typescript
import { setViewportsBatch } from 'tauri-plugin-bevy-api'

// 批量更新 3 个视口
await setViewportsBatch([
  { id: 'main', x: 0, y: 0, width: 0.7, height: 1 },
  { id: 'sidebar', x: 0.7, y: 0, width: 0.3, height: 0.5 },
  { id: 'bottom', x: 0.7, y: 0.5, width: 0.3, height: 0.5 }
])
```

**注意事项**:
- 推荐用于同时更新多个视口
- 单次 IPC 调用，减少开销
- 自动由 `BevyViewportManager` 使用

---

#### `injectKeyboard(input)`

将键盘输入事件注入到 Bevy 引擎中。

**签名**:
```typescript
function injectKeyboard(input: KeyboardInput): Promise<void>
```

**参数**:
- `input: KeyboardInput` - 键盘输入对象

**返回值**:
- `Promise<void>` - 注入完成时 resolve

**示例**:
```typescript
import { injectKeyboard } from 'tauri-plugin-bevy-api'

// 按下 W 键
await injectKeyboard({ key: 'KeyW', pressed: true })

// 释放 W 键
await injectKeyboard({ key: 'KeyW', pressed: false })

// 按下空格键
await injectKeyboard({ key: 'Space', pressed: true })
await injectKeyboard({ key: 'Space', pressed: false })
```

**注意事项**:
- 通常由 `BevyInputManager` 自动处理
- 键码格式：字母键用 `KeyA` 格式，功能键直接用名称
- 支持的键码：`KeyA`-`KeyZ`, `Digit0`-`Digit9`, `Space`, `Enter`, `Escape`, `Shift`, `Control`, `Alt` 等

---

#### `getViewportCount()`

获取当前注册的视口数量。

**签名**:
```typescript
function getViewportCount(): Promise<number>
```

**返回值**:
- `Promise<number>` - 视口数量

**示例**:
```typescript
import { getViewportCount } from 'tauri-plugin-bevy-api'

const count = await getViewportCount()
console.log(`Active viewports: ${count}`)
```

---

#### `listViewports()`

列出所有注册的视口 ID。

**签名**:
```typescript
function listViewports(): Promise<string[]>
```

**返回值**:
- `Promise<string[]>` - 视口 ID 数组

**示例**:
```typescript
import { listViewports } from 'tauri-plugin-bevy-api'

const ids = await listViewports()
console.log('Viewport IDs:', ids)
// 输出: ["main", "pip", "sidebar"]
```

---

#### `removeViewport(id)`

移除指定的视口。

**签名**:
```typescript
function removeViewport(id: string): Promise<boolean>
```

**参数**:
- `id: string` - 要移除的视口 ID

**返回值**:
- `Promise<boolean>` - `true` 如果视口被移除，`false` 如果视口不存在

**示例**:
```typescript
import { removeViewport } from 'tauri-plugin-bevy-api'

// 移除视口
const removed = await removeViewport('pip')
if (removed) {
  console.log('PIP viewport removed')
} else {
  console.log('PIP viewport not found')
}
```

**注意事项**:
- 相机会被自动销毁
- 相关资源会被清理

---

#### `syncWindowSize()`

同步 Bevy 的窗口大小与 Tauri 窗口。通常在窗口调整大小时自动调用。

**签名**:
```typescript
function syncWindowSize(): Promise<void>
```

**返回值**:
- `Promise<void>` - 同步完成时 resolve

**示例**:
```typescript
import { syncWindowSize } from 'tauri-plugin-bevy-api'
import { getCurrentWindow } from '@tauri-apps/api/window'

// 监听窗口调整大小事件
const tauriWindow = getCurrentWindow()
await tauriWindow.onResized(async () => {
  await syncWindowSize()
  // 更新视口...
})
```

**注意事项**:
- `BevyViewportManager` 自动处理此调用
- 手动调用仅在禁用自动管理时需要

---

#### `ping(value?)`

Legacy ping 命令，用于测试连接。保留用于兼容性。

**签名**:
```typescript
function ping(value?: string): Promise<string>
```

**参数**:
- `value?: string` - 可选的值，会被回显

**返回值**:
- `Promise<string>` - 回显的值或 `"pong"`

**示例**:
```typescript
import { ping } from 'tauri-plugin-bevy-api'

const result = await ping('hello')
console.log(result) // "hello"

const pong = await ping()
console.log(pong) // "pong"
```

---

#### `resetRuntime()`

重置 Bevy 运行时，用于错误恢复。当 Bevy 崩溃或遇到严重错误时，可以重新初始化运行时。

**签名**:
```typescript
function resetRuntime(): Promise<void>
```

**返回值**:
- `Promise<void>` - 重置完成时 resolve

**示例**:
```typescript
import { resetRuntime } from 'tauri-plugin-bevy-api'

// 错误恢复
try {
  await updateFrame()
} catch (error) {
  console.error('Frame update failed, resetting runtime:', error)
  await resetRuntime()
}
```

**注意事项**:
- 清除所有现有视口和相机
- 重新初始化 Bevy app
- 需要重新注册视口
- 用于错误恢复，不应频繁调用

---

#### `getRuntimeState()`

获取 Bevy 运行时的当前状态。

**签名**:
```typescript
function getRuntimeState(): Promise<RuntimeState>
```

**返回值**:
- `Promise<RuntimeState>` - 运行时状态对象

**RuntimeState 类型**:
```typescript
interface RuntimeState {
  ready: boolean;       // Bevy 是否已准备就绪
  exists: boolean;      // 运行时是否存在
  frameCount: number;   // 当前帧号
  viewportCount: number; // 当前视口数量
}
```

**示例**:
```typescript
import { getRuntimeState } from 'tauri-plugin-bevy-api'

const state = await getRuntimeState()
console.log('Ready:', state.ready)
console.log('Frame:', state.frameCount)
console.log('Viewports:', state.viewportCount)
```

---

#### `setCameraPreset(viewportId, preset)`

为指定视口设置相机预设。

**签名**:
```typescript
function setCameraPreset(viewportId: string, preset: CameraPreset): Promise<void>
```

**参数**:
- `viewportId: string` - 视口 ID
- `preset: CameraPreset` - 相机预设枚举值

**CameraPreset 枚举**:
```typescript
enum CameraPreset {
  Front = 'Front',      // 前视图
  TopDown = 'TopDown',  // 顶视图
  Side = 'Side',        // 侧视图
  Isometric = 'Isometric', // 等轴视图
  Corner = 'Corner'     // 角落视图
}
```

**示例**:
```typescript
import { setCameraPreset, CameraPreset } from 'tauri-plugin-bevy-api'

// 设置为等轴视图
await setCameraPreset('main', CameraPreset.Isometric)

// 设置为顶视图
await setCameraPreset('topView', CameraPreset.TopDown)
```

---

#### `setCameraTransform(viewportId, transform)`

为指定视口设置自定义相机变换。

**签名**:
```typescript
function setCameraTransform(viewportId: string, transform: CameraTransform): Promise<void>
```

**参数**:
- `viewportId: string` - 视口 ID
- `transform: CameraTransform` - 相机变换对象

**CameraTransform 类型**:
```typescript
interface CameraTransform {
  position: [number, number, number];  // 相机位置 [x, y, z]
  lookAt: [number, number, number];    // 观察目标 [x, y, z]
  up?: [number, number, number];       // 上方向 [x, y, z]（可选）
}
```

**示例**:
```typescript
import { setCameraTransform } from 'tauri-plugin-bevy-api'

// 设置自定义相机位置
await setCameraTransform('main', {
  position: [10, 10, 10],
  lookAt: [0, 0, 0],
  up: [0, 1, 0]
})
```

**注意事项**:
- 会覆盖之前的预设或自定义变换
- 数值使用世界坐标系

---

#### `getCameraTransform(viewportId)`

获取指定视口的当前相机变换。

**签名**:
```typescript
function getCameraTransform(viewportId: string): Promise<CameraTransform | null>
```

**参数**:
- `viewportId: string` - 视口 ID

**返回值**:
- `Promise<CameraTransform | null>` - 相机变换对象，如果视口不存在则返回 `null`

**示例**:
```typescript
import { getCameraTransform } from 'tauri-plugin-bevy-api'

const transform = await getCameraTransform('main')
if (transform) {
  console.log('Position:', transform.position)
  console.log('Looking at:', transform.lookAt)
} else {
  console.log('Viewport not found')
}
```

---

#### `setViewportFocus(viewportId)`

设置键盘焦点到指定视口。键盘输入只会发送到有焦点的视口。

**签名**:
```typescript
function setViewportFocus(viewportId: string): Promise<void>
```

**参数**:
- `viewportId: string` - 视口 ID
- 传入 `null` 或空字符串可清除焦点

**返回值**:
- `Promise<void>` - 设置完成时 resolve

**示例**:
```typescript
import { setViewportFocus } from 'tauri-plugin-bevy-api'

// 将焦点设置到主视口
await setViewportFocus('main')

// 清除焦点
await setViewportFocus('')
```

**用途**:
- 多视口场景中控制键盘输入目标
- 点击视口时自动切换焦点
- 配合 `BevyInputManager.setViewportFocus()` 使用

---

#### `getViewportFocus()`

获取当前具有键盘焦点的视口 ID。

**签名**:
```typescript
function getViewportFocus(): Promise<string | null>
```

**返回值**:
- `Promise<string | null>` - 当前焦点视口 ID，如果没有焦点则返回 `null`

**示例**:
```typescript
import { getViewportFocus } from 'tauri-plugin-bevy-api'

const focusId = await getViewportFocus()
if (focusId) {
  console.log('Current focus:', focusId)
} else {
  console.log('No viewport has focus')
}
```

---

#### `listEntities(filter?)`

列出 Bevy 场景中的实体。

**签名**:
```typescript
function listEntities(filter?: string): Promise<EntityInfo[]>
```

**参数**:
- `filter?: string` - 可选过滤器
  - `'named'` - 只返回有名称的实体
  - `'cameras'` - 只返回相机实体
  - 省略 - 返回所有实体

**返回值**:
- `Promise<EntityInfo[]>` - 实体信息数组

**EntityInfo 类型**:
```typescript
interface EntityInfo {
  id: string;           // 实体 ID（字符串形式）
  name: string | null;  // 实体名称（如果有）
}
```

**示例**:
```typescript
import { listEntities } from 'tauri-plugin-bevy-api'

// 列出所有有名称的实体
const entities = await listEntities('named')
for (const entity of entities) {
  console.log(`Entity ${entity.id}: ${entity.name}`)
}

// 列出所有相机
const cameras = await listEntities('cameras')
console.log('Cameras:', cameras.length)
```

**用途**:
- 场景浏览器和调试工具
- 实体检索和查询
- 编辑器面板显示

---

### 高级 API - BevyViewportManager

`BevyViewportManager` 类自动管理视口，跟踪 DOM 元素位置并更新 Bevy 相机。

#### 构造函数

```typescript
constructor(options?: {
  updateThreshold?: number;
  useBatchUpdates?: boolean;
})
```

**参数**:
- `options.updateThreshold` - 最小变化阈值（默认：0.001）
- `options.useBatchUpdates` - 是否使用批量更新（默认：true）

**示例**:
```typescript
import { BevyViewportManager } from 'tauri-plugin-bevy-api'

// 使用默认选项
const manager = new BevyViewportManager()

// 自定义选项
const customManager = new BevyViewportManager({
  updateThreshold: 0.005,    // 0.5% 最小变化
  useBatchUpdates: false     // 禁用批量更新
})
```

---

#### `init()`

初始化视口管理器，等待 Bevy 准备就绪并设置跟踪。

**签名**:
```typescript
async init(): Promise<void>
```

**返回值**:
- `Promise<void>` - 初始化完成时 resolve

**示例**:
```typescript
const manager = new BevyViewportManager()
await manager.init()
console.log('Viewport manager ready!')
```

**功能**:
- 等待 Bevy 准备就绪
- 设置 ResizeObserver
- 设置窗口调整大小监听器
- 设置滚动监听器
- 同步窗口大小
- 启动渲染循环

---

#### `registerViewport(id, element)`

注册一个 DOM 元素进行自动跟踪。

**签名**:
```typescript
registerViewport(id: string, element: HTMLElement): void
```

**参数**:
- `id: string` - 视口的唯一标识符
- `element: HTMLElement` - 要跟踪的 DOM 元素

**示例**:
```typescript
import { BevyViewportManager } from 'tauri-plugin-bevy-api'

const manager = new BevyViewportManager()
await manager.init()

// 获取 DOM 元素
const canvas = document.getElementById('bevy-canvas')

// 注册视口
manager.registerViewport('main', canvas)
```

**注意事项**:
- 自动计算元素的归一化坐标
- 自动跟踪元素的位置和大小变化
- 如果视口不存在，会自动创建相机

---

#### `unregisterViewport(id)`

取消注册视口并停止跟踪。

**签名**:
```typescript
unregisterViewport(id: string): void
```

**参数**:
- `id: string` - 要取消注册的视口 ID

**示例**:
```typescript
manager.unregisterViewport('main')
```

**功能**:
- 停止跟踪元素
- 从 Bevy 中移除相机
- 清理相关资源

---

#### `hasViewport(id)`

检查视口是否已注册。

**签名**:
```typescript
hasViewport(id: string): boolean
```

**参数**:
- `id: string` - 视口 ID

**返回值**:
- `boolean` - `true` 如果视口存在，否则 `false`

**示例**:
```typescript
if (manager.hasViewport('main')) {
  console.log('Main viewport exists')
}
```

---

#### `count`

获取已注册视口的数量。

**签名**:
```typescript
get count(): number
```

**返回值**:
- `number` - 视口数量

**示例**:
```typescript
console.log(`Active viewports: ${manager.count}`)
```

---

#### `isReady`

检查管理器是否已初始化并准备就绪。

**签名**:
```typescript
get isReady(): boolean
```

**返回值**:
- `boolean` - `true` 如果准备就绪，否则 `false`

**示例**:
```typescript
if (manager.isReady) {
  // 安全地使用管理器
}
```

---

#### `destroy()`

销毁管理器并清理所有资源。

**签名**:
```typescript
destroy(): void
```

**示例**:
```typescript
// 在组件卸载时清理
onUnmount(() => {
  manager.destroy()
})
```

**功能**:
- 停止渲染循环
- 断开 ResizeObserver
- 移除事件监听器
- 清理所有视口

---

### 高级 API - BevyInputManager

`BevyInputManager` 类管理键盘输入转发，将浏览器键盘事件转发到 Bevy。

#### 构造函数

```typescript
constructor()
```

**示例**:
```typescript
import { BevyInputManager } from 'tauri-plugin-bevy-api'

const inputManager = new BevyInputManager()
```

---

#### `attachKeyboardListeners(onKeyDown?, onKeyUp?)`

附加键盘事件监听器到窗口。

**签名**:
```typescript
attachKeyboardListeners(
  onKeyDown?: (event: KeyboardEvent) => void,
  onKeyUp?: (event: KeyboardEvent) => void
): void
```

**参数**:
- `onKeyDown` - 键按下事件的回调函数
- `onKeyUp` - 键释放事件的回调函数

**示例**:
```typescript
const inputManager = new BevyInputManager()

inputManager.attachKeyboardListeners(
  (event) => console.log('Key down:', event.code),
  (event) => console.log('Key up:', event.code)
)
```

**功能**:
- 监听 `keydown` 和 `keyup` 事件
- 将事件转换为 Bevy 键码并注入
- 调用提供的回调函数

---

#### `detachKeyboardListeners()`

分离键盘事件监听器。

**签名**:
```typescript
detachKeyboardListeners(): void
```

**示例**:
```typescript
onUnmount(() => {
  inputManager.detachKeyboardListeners()
})
```

---

#### `isAttached`

检查监听器当前是否已附加。

**签名**:
```typescript
get isAttached(): boolean
```

**返回值**:
- `boolean` - `true` 如果已附加，否则 `false`

**示例**:
```typescript
if (inputManager.isAttached) {
  console.log('Keyboard listeners are active')
}
```

---

#### `setViewportFocus(viewportId)` ⭐ NEW

设置键盘焦点到指定视口。

**签名**:
```typescript
setViewportFocus(viewportId: string | null): Promise<void>
```

**参数**:
- `viewportId: string | null` - 视口 ID，传入 `null` 清除焦点

**示例**:
```typescript
// 将焦点设置到主视口
await inputManager.setViewportFocus('main')

// 清除焦点
await inputManager.setViewportFocus(null)
```

**用途**:
- 多视口场景中控制键盘输入目标
- 点击视口时自动切换焦点
- 配合视口的点击事件使用

---

#### `getViewportFocus()` ⭐ NEW

获取当前具有键盘焦点的视口 ID。

**签名**:
```typescript
getViewportFocus(): Promise<string | null>
```

**返回值**:
- `Promise<string | null>` - 当前焦点视口 ID，如果没有焦点则返回 `null`

**示例**:
```typescript
const focusId = await inputManager.getViewportFocus()
if (focusId) {
  console.log('Current focus:', focusId)
} else {
  console.log('No viewport has focus')
}
```

---

### 高级 API - BevyMouseInputManager

`BevyMouseInputManager` 类管理每个视口的鼠标输入，实现 hover、click 和 drag 交互。

#### 构造函数

```typescript
constructor()
```

**示例**:
```typescript
import { BevyMouseInputManager } from 'tauri-plugin-bevy-api'

const mouseManager = new BevyMouseInputManager()
```

---

#### `attachViewportMouseListeners(id, element)`

为指定视口元素附加鼠标事件监听器。

**签名**:
```typescript
attachViewportMouseListeners(
  id: string,
  element: HTMLElement
): void
```

**参数**:
- `id: string` - 视口的唯一标识符
- `element: HTMLElement` - 要监听鼠标事件的 DOM 元素

**示例**:
```typescript
const mouseManager = new BevyMouseInputManager()

// 为每个视口附加鼠标监听器
mouseManager.attachViewportMouseListeners('main', mainViewportElement)
mouseManager.attachViewportMouseListeners('pip', pipViewportElement)
```

**功能**:
- 监听 `mousemove`、`mousedown`、`mouseup` 事件
- 计算视口相对的归一化坐标 (0-1)
- 将事件发送到 Bevy 的 picking 系统
- 自动处理坐标转换

**⚠️ 重要**: 每个视口都需要单独调用此方法！

---

#### `detachViewportMouseListeners(id)`

移除指定视口的鼠标事件监听器。

**签名**:
```typescript
detachViewportMouseListeners(id: string): void
```

**参数**:
- `id: string` - 要移除监听器的视口 ID

**示例**:
```typescript
mouseManager.detachViewportMouseListeners('main')
```

---

#### `detachAll()`

移除所有视口的鼠标事件监听器。

**签名**:
```typescript
detachAll(): void
```

**示例**:
```typescript
// 组件卸载时清理
onUnmount(() => {
  mouseManager.detachAll()
})
```

---

#### 鼠标事件流程

```
┌─────────────────────────────────────────────────────────┐
│                     Frontend (Browser)                  │
│                                                          │
│  ┌──────────────┐        ┌──────────────────────┐      │
│  │ DOM Element  │───────→│ Mouse Event Listener │      │
│  │ (viewport)   │        │ (calculate coords)    │      │
│  └──────────────┘        └──────────┬───────────┘      │
│                                      │                   │
│                                      │ injectMouse()     │
│                                      ↓                   │
│                           ┌─────────────────────┐       │
│                           │ Viewport-relative   │       │
│                           │ coords (0-1)        │       │
│                           └─────────────────────┘       │
└────────────────────────────────────┼────────────────────┘
                                     │ IPC Call
                                     ↓
┌─────────────────────────────────────────────────────────┐
│                      Rust Backend                       │
│                                                          │
│  ┌──────────────────────────────────────────────────┐   │
│  │ inject_mouse() - Convert coords                  │   │
│  │ viewport-relative (0-1) → window-relative (0-1)  │   │
│  └───────────────┬──────────────────────────────────┘   │
│                  ↓                                       │
│  ┌──────────────────────────────────────────────────┐   │
│  │ ViewportInputState (Resource)                    │   │
│  │ - mouse_position per viewport                    │   │
│  │ - mouse_buttons state                            │   │
│  │ - hovered_viewport                               │   │
│  └───────────────┬──────────────────────────────────┘   │
│                  ↓                                       │
│  ┌──────────────────────────────────────────────────┐   │
│  │ sync_mouse_to_picking (System)                   │   │
│  │ - Send Move events with delta                    │   │
│  │ - Send Press/Release events                      │   │
│  └───────────────┬──────────────────────────────────┘   │
│                  ↓                                       │
│  ┌──────────────────────────────────────────────────┐   │
│  │ Bevy Picking System                              │   │
│  │ - Hover detection                                │   │
│  │ - Click detection                                │   │
│  │ - Drag detection                                 │   │
│  └──────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────┘
```

---

#### 使用示例

**多视口鼠标交互**:
```svelte
<script>
  import { onMount, onDestroy } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  let bevy = null
  let mainViewport = null
  let pipViewport = null

  onMount(async () => {
    bevy = await createBevyIntegration()

    // 注册视口
    bevy.viewports.registerViewport('main', mainViewport)
    bevy.viewports.registerViewport('pip', pipViewport)

    // 为每个视口附加鼠标监听器！
    bevy.mouseInput.attachViewportMouseListeners('main', mainViewport)
    bevy.mouseInput.attachViewportMouseListeners('pip', pipViewport)
  })

  onDestroy(() => {
    if (bevy) {
      bevy.mouseInput.detachAll()
      bevy.viewports.destroy()
    }
  })
</script>

<div class="layout">
  <div bind:this={mainViewport} class="viewport main"></div>
  <div bind:this={pipViewport} class="viewport pip"></div>
</div>
```

---

### 高级 API - BevyCameraManager ⭐ NEW

`BevyCameraManager` 类提供相机配置功能，支持预设和自定义变换。

#### 构造函数

```typescript
constructor()
```

**示例**:
```typescript
import { BevyCameraManager } from 'tauri-plugin-bevy-api'

const cameraManager = new BevyCameraManager()
```

---

#### `setPreset(viewportId, preset)`

为指定视口设置相机预设。

**签名**:
```typescript
setPreset(viewportId: string, preset: CameraPreset): Promise<void>
```

**参数**:
- `viewportId: string` - 视口 ID
- `preset: CameraPreset` - 相机预设枚举值

**预设类型**:
```typescript
enum CameraPreset {
  Front = 'Front',           // 前视图 - 从正面观察
  TopDown = 'TopDown',       // 顶视图 - 从顶部向下观察
  Side = 'Side',             // 侧视图 - 从侧面观察
  Isometric = 'Isometric',   // 等轴视图 - 45度角视图
  Corner = 'Corner'          // 角落视图 - 对角线视图
}
```

**示例**:
```typescript
const cameraManager = new BevyCameraManager()

// 设置为等轴视图
await cameraManager.setPreset('main', CameraPreset.Isometric)

// 设置为顶视图
await cameraManager.setPreset('topView', CameraPreset.TopDown)
```

---

#### `setTransform(viewportId, transform)`

为指定视口设置自定义相机变换。

**签名**:
```typescript
setTransform(viewportId: string, transform: CameraTransform): Promise<void>
```

**参数**:
- `viewportId: string` - 视口 ID
- `transform: CameraTransform` - 相机变换对象

**示例**:
```typescript
// 设置自定义相机
await cameraManager.setTransform('main', {
  position: [10, 10, 10],
  lookAt: [0, 0, 0]
})
```

---

#### `getTransform(viewportId)`

获取指定视口的当前相机变换。

**签名**:
```typescript
getTransform(viewportId: string): Promise<CameraTransform | null>
```

**示例**:
```typescript
const transform = await cameraManager.getTransform('main')
if (transform) {
  console.log('Position:', transform.position)
}
```

---

#### `setPresetBatch(viewportIds, preset)`

批量设置多个视口的相机预设。

**签名**:
```typescript
setPresetBatch(viewportIds: string[], preset: CameraPreset): Promise<void>
```

**示例**:
```typescript
// 为所有视口设置相同的预设
await cameraManager.setPresetBatch(
  ['main', 'pip', 'sidebar'],
  CameraPreset.Isometric
)
```

---

#### `static createTransform(position, lookAt, up?)`

创建相机变换对象的静态辅助方法。

**签名**:
```typescript
static createTransform(
  position: [number, number, number],
  lookAt: [number, number, number],
  up?: [number, number, number]
): CameraTransform
```

**示例**:
```typescript
const transform = BevyCameraManager.createTransform(
  [5, 5, 5],  // position
  [0, 0, 0],  // lookAt
  [0, 1, 0]   // up (optional)
)
```

---

#### `static CameraPresets`

相机预设常量对象，方便访问预设值。

```typescript
const CameraPresets = {
  FRONT: 'Front',
  TOP_DOWN: 'TopDown',
  SIDE: 'Side',
  ISOMETRIC: 'Isometric',
  CORNER: 'Corner'
} as const
```

**示例**:
```typescript
import { CameraPresets } from 'tauri-plugin-bevy-api'

await cameraManager.setPreset('main', CameraPresets.ISOMETRIC)
```

---

### 高级 API - BevySceneManager ⭐ NEW

`BevySceneManager` 类提供场景查询功能，用于列出和查找 Bevy 实体。

#### 构造函数

```typescript
constructor()
```

**示例**:
```typescript
import { BevySceneManager } from 'tauri-plugin-bevy-api'

const sceneManager = new BevySceneManager()
```

---

#### `listNamed()`

列出所有有名称的实体。

**签名**:
```typescript
listNamed(): Promise<EntityInfo[]>
```

**返回值**:
- `Promise<EntityInfo[]>` - 有名称的实体数组

**示例**:
```typescript
const entities = await sceneManager.listNamed()
for (const entity of entities) {
  console.log(`${entity.name} (ID: ${entity.id})`)
}
```

---

#### `listCameras()`

列出所有相机实体。

**签名**:
```typescript
listCameras(): Promise<EntityInfo[]>
```

**示例**:
```typescript
const cameras = await sceneManager.listCameras()
console.log(`Found ${cameras.length} cameras`)
```

---

#### `list(filter?)`

通用实体列表方法，支持过滤。

**签名**:
```typescript
list(filter?: 'named' | 'cameras' | 'all'): Promise<EntityInfo[]>
```

**参数**:
- `filter?: 'named' | 'cameras' | 'all'` - 过滤器类型（默认：'all'）

**示例**:
```typescript
// 列出所有实体
const all = await sceneManager.list('all')

// 只列出有名称的
const named = await sceneManager.list('named')

// 只列出相机
const cameras = await sceneManager.list('cameras')
```

---

#### `findByName(name)`

按名称查找实体。

**签名**:
```typescript
findByName(name: string): Promise<EntityInfo | undefined>
```

**参数**:
- `name: string` - 要查找的实体名称

**示例**:
```typescript
const cube = await sceneManager.findByName('Cube')
if (cube) {
  console.log(`Found cube with ID: ${cube.id}`)
} else {
  console.log('Cube not found')
}
```

---

#### `getById(id)`

按 ID 查找实体。

**签名**:
```typescript
getById(id: string): Promise<EntityInfo | undefined>
```

**参数**:
- `id: string` - 实体 ID（字符串形式）

**示例**:
```typescript
const entity = await sceneManager.getById('123')
if (entity) {
  console.log(`Entity: ${entity.name}`)
}
```

---

#### 使用场景示例

**场景浏览器**:
```typescript
<script lang="ts">
  import { onMount } from 'svelte'
  import { BevySceneManager } from 'tauri-plugin-bevy-api'

  let entities: EntityInfo[] = []

  onMount(async () => {
    const scene = new BevySceneManager()
    entities = await scene.listNamed()
  })
</script>

{#each entities as entity}
  <div>{entity.name} (ID: {entity.id})</div>
{/each}
```

**实体搜索**:
```typescript
const scene = new BevySceneManager()

// 查找特定实体
const player = await scene.findByName('Player')
if (player) {
  console.log('Player found:', player.id)
}

// 列出所有相机
const cameras = await scene.listCameras()
console.log('Active cameras:', cameras.length)
```

---

### 集成工厂 - createBevyIntegration

推荐使用的工厂函数，创建完整的 Bevy 集成，包括视口、输入和相机管理。

#### 函数签名

```typescript
function createBevyIntegration(): Promise<BevyIntegration>
```

#### 返回类型

```typescript
interface BevyIntegration {
  viewports: BevyViewportManager;
  input: BevyInputManager;
  mouseInput: BevyMouseInputManager;
  cameras: BevyCameraManager;        // ⭐ NEW
  scene: BevySceneManager;           // ⭐ NEW
  ready: boolean;
}
```

**字段**:
- `viewports` - 视口管理器实例
- `input` - 键盘输入管理器实例
- `mouseInput` - 鼠标输入管理器实例
- `cameras` - 相机管理器实例 ⭐ NEW
- `scene` - 场景管理器实例 ⭐ NEW
- `ready` - Bevy 是否准备就绪

---

#### 使用示例

```typescript
import { createBevyIntegration, CameraPresets } from 'tauri-plugin-bevy-api'

// 创建集成
const bevy = await createBevyIntegration()

// 检查状态
console.log('Bevy ready:', bevy.ready)

// 注册视口
const canvas = document.getElementById('bevy-canvas')
bevy.viewports.registerViewport('main', canvas)

// 启用键盘输入
bevy.input.attachKeyboardListeners()

// ⭐ NEW: 设置相机预设
await bevy.cameras.setPreset('main', CameraPresets.ISOMETRIC)

// ⭐ NEW: 查询场景实体
const entities = await bevy.scene.listNamed()
console.log('Entities:', entities.length)

// 组件卸载时清理
onUnmount(() => {
  bevy.viewports.destroy()
  bevy.input.detachKeyboardListeners()
})
```

**功能**:
- 自动初始化 Bevy 运行时
- 创建视口、输入和相机管理器
- 等待 Bevy 准备就绪
- 返回集成的管理器对象

---

### 类型定义

#### ViewportConfig

视口配置对象，使用归一化坐标。

```typescript
interface ViewportConfig {
  /** 视口的唯一标识符 */
  id: string;

  /** X 位置（归一化坐标 0-1） */
  x: number;

  /** Y 位置（归一化坐标 0-1） */
  y: number;

  /** 宽度（归一化坐标 0-1） */
  width: number;

  /** 高度（归一化坐标 0-1） */
  height: number;
}
```

**示例**:
```typescript
const config: ViewportConfig = {
  id: 'main',
  x: 0,
  y: 0,
  width: 1,
  height: 1
}
```

---

#### KeyboardInput

键盘输入对象，用于注入键盘事件。

```typescript
interface KeyboardInput {
  /** 键码（例如："KeyW", "Space", "Enter", "Escape"） */
  key: string;

  /** 键是否被按下（true）或释放（false） */
  pressed: boolean;
}
```

**示例**:
```typescript
const input: KeyboardInput = {
  key: 'KeyW',
  pressed: true
}
```

---

#### CameraPreset ⭐ NEW

相机预设枚举，定义常用的相机角度。

```typescript
enum CameraPreset {
  /** 前视图 - 从正面 (0, 0, 10) 观察 */
  Front = 'Front',

  /** 顶视图 - 从顶部 (0, 10, 0) 向下观察 */
  TopDown = 'TopDown',

  /** 侧视图 - 从侧面 (10, 0, 0) 观察 */
  Side = 'Side',

  /** 等轴视图 - 45度角视图 */
  Isometric = 'Isometric',

  /** 角落视图 - 对角线视图 */
  Corner = 'Corner'
}
```

**示例**:
```typescript
import { CameraPreset } from 'tauri-plugin-bevy-api'

await setCameraPreset('main', CameraPreset.Isometric)
```

---

#### CameraTransform ⭐ NEW

相机变换对象，定义相机的位置和朝向。

```typescript
interface CameraTransform {
  /** 相机在世界空间中的位置 [x, y, z] */
  position: [number, number, number];

  /** 相机观察的目标点 [x, y, z] */
  lookAt: [number, number, number];

  /** 上方向向量 [x, y, z]（默认：[0, 1, 0]） */
  up?: [number, number, number];
}
```

**示例**:
```typescript
const transform: CameraTransform = {
  position: [10, 10, 10],
  lookAt: [0, 0, 0],
  up: [0, 1, 0]
}

await setCameraTransform('main', transform)
```

---

#### RuntimeState ⭐ NEW

运行时状态对象，描述 Bevy 运行时的当前状态。

```typescript
interface RuntimeState {
  /** Bevy 是否已准备就绪 */
  ready: boolean;

  /** 运行时是否存在 */
  exists: boolean;

  /** 当前帧号 */
  frameCount: number;

  /** 当前视口数量 */
  viewportCount: number;
}
```

**示例**:
```typescript
const state = await getRuntimeState()
console.log(`Frame ${state.frameCount}, Viewports: ${state.viewportCount}`)
```

---

#### EntityInfo ⭐ NEW

实体信息对象，描述 Bevy 场景中的一个实体。

```typescript
interface EntityInfo {
  /** 实体 ID（字符串形式） */
  id: string;

  /** 实体名称（如果有） */
  name: string | null;
}
```

**示例**:
```typescript
const entities = await listEntities('named')
for (const entity of entities) {
  console.log(`${entity.name} (ID: ${entity.id})`)
}
```

---

#### BevyOptions

Bevy 插件配置选项（在 Rust 端使用）。

```typescript
interface BevyOptions {
  /** 目标帧率（默认：60） */
  targetFps?: number;

  /** 窗口是否应该透明（默认：true） */
  transparent?: boolean;

  /** 是否启用 Bevy UI 插件（默认：false） */
  enableUi?: boolean;

  /** 是否启用 Bevy 音频插件（默认：false） */
  enableAudio?: boolean;

  /** 是否启用 Bevy 动画插件（默认：false） */
  enableAnimation?: boolean;

  /** 是否启用 Bevy GLTF 插件（默认：false） */
  enableGltf?: boolean;
}
```

**注意**: 这些选项在插件初始化时配置，不在 JavaScript API 中直接使用。

---

#### BevyIntegration

由 `createBevyIntegration` 返回的集成对象。

```typescript
interface BevyIntegration {
  /** 视口管理器实例 */
  viewports: BevyViewportManager;

  /** 键盘输入管理器实例 */
  input: BevyInputManager;

  /** 鼠标输入管理器实例 */
  mouseInput: BevyMouseInputManager;

  /** 相机管理器实例 */ ⭐ NEW
  cameras: BevyCameraManager;

  /** 场景管理器实例 */ ⭐ NEW
  scene: BevySceneManager;

  /** Bevy 是否准备就绪 */
  ready: boolean;
}
```

---

## 使用示例

本节提供了完整的使用示例，每个示例都可以直接复制粘贴使用。

### 示例 1：基础单视口

最简单的单视口应用，展示基本设置。

#### Svelte 版本

```svelte
<script>
  import { onMount } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  let bevy = null
  let canvasRef = null
  let ready = false
  let error = null

  onMount(async () => {
    try {
      // 创建 Bevy 集成
      bevy = await createBevyIntegration()
      ready = bevy.ready

      // 注册单个全屏视口
      bevy.viewports.registerViewport('main', canvasRef)

      console.log('Bevy initialized successfully')
      console.log('Viewport count:', bevy.viewports.count)
    } catch (e) {
      error = e.message
      console.error('Failed to initialize Bevy:', e)
    }

    // 清理函数
    return () => {
      if (bevy) {
        bevy.viewports.destroy()
      }
    }
  })
</script>

<div class="container">
  {#if error}
    <div class="error">
      <h2>Initialization Error</h2>
      <p>{error}</p>
    </div>
  {:else}
    <div class="header">
      <h1>Single Viewport Demo</h1>
      {#if ready}
        <span class="badge success">✓ Ready</span>
      {:else}
        <span class="badge loading">Loading...</span>
      {/if}
    </div>

    <div bind:this={canvasRef} class="viewport"></div>

    <div class="info">
      <p>Viewport Count: {bevy?.viewports.count || 0}</p>
      <p>Viewport IDs: {bevy?.viewports.hasViewport('main') ? '["main"]' : '[]'}</p>
    </div>
  {/if}
</div>

<style>
  .container {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 1rem;
    gap: 1rem;
    background: #0f172a;
    color: #e2e8f0;
  }

  .header {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .header h1 {
    margin: 0;
    font-size: 1.5rem;
  }

  .badge {
    padding: 0.25rem 0.75rem;
    border-radius: 999px;
    font-size: 0.875rem;
    font-weight: 500;
  }

  .badge.success {
    background: #10b981;
    color: white;
  }

  .badge.loading {
    background: #f59e0b;
    color: white;
  }

  .viewport {
    flex: 1;
    background: #1e293b;
    border-radius: 0.5rem;
    overflow: hidden;
    border: 2px solid #334155;
  }

  .info {
    display: flex;
    gap: 2rem;
    padding: 0.75rem;
    background: #1e293b;
    border-radius: 0.5rem;
    font-family: monospace;
    font-size: 0.875rem;
  }

  .error {
    padding: 2rem;
    background: #7f1d1d;
    border-radius: 0.5rem;
    color: #fecaca;
  }

  .error h2 {
    margin-top: 0;
  }
</style>
```

#### React 版本

```tsx
import { useEffect, useRef, useState } from 'react'
import { createBevyIntegration } from 'tauri-plugin-bevy-api'

function App() {
  const canvasRef = useRef<HTMLDivElement>(null)
  const [ready, setReady] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const bevyRef = useRef<any>(null)

  useEffect(() => {
    let mounted = true

    const initBevy = async () => {
      try {
        const bevy = await createBevyIntegration()

        if (!mounted) {
          bevy.viewports.destroy()
          return
        }

        bevyRef.current = bevy
        setReady(bevy.ready)

        if (canvasRef.current) {
          bevy.viewports.registerViewport('main', canvasRef.current)
        }

        console.log('Viewport count:', bevy.viewports.count)
      } catch (e: any) {
        if (mounted) {
          setError(e.message)
        }
        console.error('Failed to initialize Bevy:', e)
      }
    }

    initBevy()

    return () => {
      mounted = false
      if (bevyRef.current) {
        bevyRef.current.viewports.destroy()
      }
    }
  }, [])

  if (error) {
    return (
      <div className="error">
        <h2>Initialization Error</h2>
        <p>{error}</p>
      </div>
    )
  }

  return (
    <div className="container">
      <div className="header">
        <h1>Single Viewport Demo</h1>
        {ready ? (
          <span className="badge success">✓ Ready</span>
        ) : (
          <span className="badge loading">Loading...</span>
        )}
      </div>

      <div ref={canvasRef} className="viewport" />

      <div className="info">
        <p>Viewport Count: {bevyRef.current?.viewports.count || 0}</p>
        <p>Viewport IDs: {bevyRef.current?.viewports.hasViewport('main') ? '["main"]' : '[]'}</p>
      </div>
    </div>
  )
}

export default App
```

**预期结果**:
- 全屏 3D 视口显示旋转的立方体
- 状态指示器显示 "Ready"
- 信息面板显示视口统计

---

### 示例 2：多视口布局

创建三个独立的视口：主视图、画中画（PIP）和侧边栏。

#### Svelte 版本

```svelte
<script>
  import { onMount } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  let bevy = null
  let mainView = null
  let pipView = null
  let sidebarView = null
  let ready = false
  let viewportCount = 0

  onMount(async () => {
    try {
      bevy = await createBevyIntegration()
      ready = bevy.ready

      // 注册三个视口
      bevy.viewports.registerViewport('main', mainView)
      bevy.viewports.registerViewport('pip', pipView)
      bevy.viewports.registerViewport('sidebar', sidebarView)

      viewportCount = bevy.viewports.count
      console.log(`Initialized ${viewportCount} viewports`)
    } catch (e) {
      console.error('Failed to initialize Bevy:', e)
    }

    return () => {
      if (bevy) {
        bevy.viewports.destroy()
      }
    }
  })
</script>

<div class="layout">
  <div class="header">
    <h1>Multi-Viewport Demo</h1>
    {#if ready}
      <span class="badge success">✓ {viewportCount} Viewports</span>
    {:else}
      <span class="badge loading">Loading...</span>
    {/if}
  </div>

  <div class="main-area">
    <div bind:this={mainView} class="viewport main">
      <span class="label">Main View</span>
    </div>

    <div class="side-area">
      <div bind:this={sidebarView} class="viewport sidebar">
        <span class="label">Sidebar</span>
      </div>

      <div bind:this={pipView} class="viewport pip">
        <span class="label">PIP</span>
      </div>
    </div>
  </div>

  <div class="info-panel">
    <div class="info-item">
      <strong>Main View:</strong> Full height, 70% width
    </div>
    <div class="info-item">
      <strong>Sidebar:</strong> Top half, 30% width
    </div>
    <div class="info-item">
      <strong>PIP:</strong> Bottom half, 30% width
    </div>
  </div>
</div>

<style>
  .layout {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 1rem;
    gap: 1rem;
    background: #0f172a;
    color: #e2e8f0;
  }

  .header {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .header h1 {
    margin: 0;
    font-size: 1.5rem;
  }

  .badge {
    padding: 0.25rem 0.75rem;
    border-radius: 999px;
    font-size: 0.875rem;
    font-weight: 500;
  }

  .badge.success {
    background: #10b981;
    color: white;
  }

  .badge.loading {
    background: #f59e0b;
    color: white;
  }

  .main-area {
    display: flex;
    flex: 1;
    gap: 1rem;
    min-height: 0;
  }

  .viewport {
    position: relative;
    background: #1e293b;
    border-radius: 0.5rem;
    overflow: hidden;
    border: 2px solid #334155;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .viewport.main {
    flex: 7;
  }

  .side-area {
    flex: 3;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .viewport.sidebar {
    flex: 1;
  }

  .viewport.pip {
    flex: 1;
  }

  .label {
    position: absolute;
    top: 0.5rem;
    left: 0.5rem;
    padding: 0.25rem 0.5rem;
    background: rgba(0, 0, 0, 0.7);
    border-radius: 0.25rem;
    font-size: 0.75rem;
    font-weight: 500;
    pointer-events: none;
  }

  .info-panel {
    display: flex;
    gap: 1rem;
    padding: 0.75rem;
    background: #1e293b;
    border-radius: 0.5rem;
    font-size: 0.875rem;
  }

  .info-item {
    flex: 1;
  }
</style>
```

**布局示意**:
```
┌─────────────────────────────────────────────┐
│ Multi-Viewport Demo                    ✓ 3  │
├───────────────────────────┬─────────────────┤
│                           │                 │
│                           │   Sidebar       │
│     Main View (70%)       │                 │
│                           ├─────────────────┤
│                           │                 │
│                           │     PIP         │
└───────────────────────────┴─────────────────┘
```

**预期结果**:
- 三个独立的 3D 视口，每个显示不同的相机角度
- 主视图占据左侧 70%
- 侧边栏和 PIP 在右侧 30% 垂直排列
- 每个视口有标签标识

---

### 示例 3：动态视口管理

演示如何在运行时动态添加、移除视口。

```svelte
<script>
  import { onMount } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  let bevy = null
  let ready = false
  let viewports = []
  let nextId = 1

  onMount(async () => {
    bevy = await createBevyIntegration()
    ready = bevy.ready

    // 初始添加一个视口
    addViewport()
  })

  function addViewport() {
    const id = `viewport-${nextId++}`
    viewports = [...viewports, { id, element: null }]

    // 等待 DOM 更新后注册视口
    setTimeout(() => {
      const viewport = viewports.find(v => v.id === id)
      if (viewport && viewport.element) {
        bevy.viewports.registerViewport(id, viewport.element)
      }
    }, 0)
  }

  function removeViewport(id) {
    bevy.viewports.unregisterViewport(id)
    viewports = viewports.filter(v => v.id !== id)
  }

  function removeAll() {
    viewports.forEach(v => bevy.viewports.unregisterViewport(v.id))
    viewports = []
  }

  function refreshStatus() {
    const count = bevy.viewports.count
    const ids = []
    for (let i = 0; i < count; i++) {
      ids.push(`viewport-${i + 1}`)
    }
    alert(`Active Viewports: ${count}\nIDs: ${ids.join(', ')}`)
  }
</script>

<div class="container">
  <div class="header">
    <h1>Dynamic Viewport Management</h1>
    {#if ready}
      <span class="badge success">✓ Ready</span>
    {:else}
      <span class="badge loading">Loading...</span>
    {/if}
  </div>

  <div class="controls">
    <button on:click={addViewport}>+ Add Viewport</button>
    <button on:click={removeAll} disabled={viewports.length === 0}>
      Remove All
    </button>
    <button on:click={refreshStatus}>Refresh Status</button>
  </div>

  <div class="stats">
    <p>Active Viewports: {viewports.length}</p>
  </div>

  <div class="viewport-grid">
    {#each viewports as viewport (viewport.id)}
      <div bind:this={viewport.element} class="viewport-card">
        <div class="viewport-header">
          <span>{viewport.id}</span>
          <button on:click={() => removeViewport(viewport.id)}>✕</button>
        </div>
        <div class="viewport-content"></div>
      </div>
    {/each}
  </div>
</div>

<style>
  .container {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 1rem;
    gap: 1rem;
    background: #0f172a;
    color: #e2e8f0;
  }

  .header {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .header h1 {
    margin: 0;
    font-size: 1.5rem;
  }

  .badge {
    padding: 0.25rem 0.75rem;
    border-radius: 999px;
    font-size: 0.875rem;
    font-weight: 500;
  }

  .badge.success {
    background: #10b981;
    color: white;
  }

  .badge.loading {
    background: #f59e0b;
    color: white;
  }

  .controls {
    display: flex;
    gap: 0.5rem;
  }

  button {
    padding: 0.5rem 1rem;
    background: #3b82f6;
    color: white;
    border: none;
    border-radius: 0.375rem;
    cursor: pointer;
    font-weight: 500;
  }

  button:hover:not(:disabled) {
    background: #2563eb;
  }

  button:disabled {
    background: #475569;
    cursor: not-allowed;
    opacity: 0.5;
  }

  .stats {
    padding: 0.75rem;
    background: #1e293b;
    border-radius: 0.5rem;
    font-family: monospace;
  }

  .viewport-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 1rem;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .viewport-card {
    display: flex;
    flex-direction: column;
    background: #1e293b;
    border-radius: 0.5rem;
    overflow: hidden;
    border: 2px solid #334155;
  }

  .viewport-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.5rem 0.75rem;
    background: #334155;
    font-size: 0.875rem;
    font-weight: 500;
  }

  .viewport-header button {
    padding: 0.25rem 0.5rem;
    background: #ef4444;
    font-size: 0.875rem;
  }

  .viewport-header button:hover {
    background: #dc2626;
  }

  .viewport-content {
    flex: 1;
    min-height: 200px;
    background: #0f172a;
  }
</style>
```

**功能**:
- ✓ 动态添加新视口
- ✓ 移除单个或所有视口
- ✓ 实时显示视口统计
- ✓ 网格布局自动适应

---

### 示例 4：键盘输入控制

演示如何捕获键盘输入并控制 Bevy 场景。

```svelte
<script>
  import { onMount } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  let bevy = null
  let canvasRef = null
  let ready = false
  let keyLog = []
  let pressedKeys = new Set()

  onMount(async () => {
    try {
      bevy = await createBevyIntegration()
      ready = bevy.ready

      bevy.viewports.registerViewport('main', canvasRef)

      // 附加键盘监听器
      bevy.input.attachKeyboardListeners(
        handleKeyDown,
        handleKeyUp
      )
    } catch (e) {
      console.error('Failed to initialize Bevy:', e)
    }

    return () => {
      if (bevy) {
        bevy.viewports.destroy()
        bevy.input.detachKeyboardListeners()
      }
    }
  })

  function handleKeyDown(event) {
    pressedKeys.add(event.code)
    addLog(`↓ ${event.code}`, 'down')
  }

  function handleKeyUp(event) {
    pressedKeys.delete(event.code)
    addLog(`↑ ${event.code}`, 'up')
  }

  function addLog(message, type) {
    const timestamp = new Date().toLocaleTimeString()
    keyLog = [{ timestamp, message, type }, ...keyLog].slice(0, 20)
  }

  function clearLog() {
    keyLog = []
  }
</script>

<div class="container">
  <div class="header">
    <h1>Keyboard Input Demo</h1>
    {#if ready}
      <span class="badge success">✓ Ready</span>
    {:else}
      <span class="badge loading">Loading...</span>
    {/if}
  </div>

  <div class="main-content">
    <div bind:this={canvasRef} class="viewport"></div>

    <div class="side-panel">
      <div class="panel-section">
        <h3>Pressed Keys</h3>
        <div class="keys-list">
          {#if pressedKeys.size > 0}
            {#each Array.from(pressedKeys) as key}
              <span class="key-badge">{key}</span>
            {/each}
          {:else}
            <p class="empty">No keys pressed</p>
          {/if}
        </div>
      </div>

      <div class="panel-section">
        <div class="section-header">
          <h3>Key Log</h3>
          <button on:click={clearLog}>Clear</button>
        </div>
        <div class="log-list">
          {#each keyLog as entry}
            <div class="log-entry {entry.type}">
              <span class="timestamp">{entry.timestamp}</span>
              <span class="message">{entry.message}</span>
            </div>
          {/each}
          {#if keyLog.length === 0}
            <p class="empty">No events yet</p>
          {/if}
        </div>
      </div>

      <div class="panel-section">
        <h3>Instructions</h3>
        <ul class="instructions">
          <li>Press any key to see it logged</li>
          <li>Keys are forwarded to Bevy engine</li>
          <li>Try WASD, arrow keys, space, etc.</li>
        </ul>
      </div>
    </div>
  </div>
</div>

<style>
  .container {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 1rem;
    gap: 1rem;
    background: #0f172a;
    color: #e2e8f0;
  }

  .header {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .header h1 {
    margin: 0;
    font-size: 1.5rem;
  }

  .badge {
    padding: 0.25rem 0.75rem;
    border-radius: 999px;
    font-size: 0.875rem;
    font-weight: 500;
  }

  .badge.success {
    background: #10b981;
    color: white;
  }

  .badge.loading {
    background: #f59e0b;
    color: white;
  }

  .main-content {
    display: flex;
    flex: 1;
    gap: 1rem;
    min-height: 0;
  }

  .viewport {
    flex: 1;
    background: #1e293b;
    border-radius: 0.5rem;
    overflow: hidden;
    border: 2px solid #334155;
  }

  .side-panel {
    width: 300px;
    display: flex;
    flex-direction: column;
    gap: 1rem;
    overflow-y: auto;
  }

  .panel-section {
    background: #1e293b;
    border-radius: 0.5rem;
    padding: 1rem;
  }

  .panel-section h3 {
    margin-top: 0;
    margin-bottom: 0.75rem;
    font-size: 1rem;
  }

  .section-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 0.75rem;
  }

  .section-header h3 {
    margin: 0;
  }

  .section-header button {
    padding: 0.25rem 0.5rem;
    background: #3b82f6;
    color: white;
    border: none;
    border-radius: 0.25rem;
    font-size: 0.75rem;
    cursor: pointer;
  }

  .keys-list {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    min-height: 40px;
  }

  .key-badge {
    padding: 0.25rem 0.5rem;
    background: #3b82f6;
    border-radius: 0.25rem;
    font-size: 0.75rem;
    font-family: monospace;
  }

  .log-list {
    max-height: 200px;
    overflow-y: auto;
    font-family: monospace;
    font-size: 0.75rem;
  }

  .log-entry {
    display: flex;
    gap: 0.5rem;
    padding: 0.25rem 0;
    border-bottom: 1px solid #334155;
  }

  .log-entry:last-child {
    border-bottom: none;
  }

  .log-entry.down {
    color: #10b981;
  }

  .log-entry.up {
    color: #ef4444;
  }

  .timestamp {
    color: #64748b;
  }

  .message {
    flex: 1;
  }

  .instructions {
    margin: 0;
    padding-left: 1.25rem;
    font-size: 0.875rem;
    line-height: 1.5;
  }

  .instructions li {
    margin-bottom: 0.5rem;
  }

  .empty {
    color: #64748b;
    font-style: italic;
    text-align: center;
    margin: 1rem 0;
  }
</style>
```

**功能**:
- ✓ 实时显示按下的键
- ✓ 事件日志记录
- ✓ 键盘输入自动转发到 Bevy
- ✓ 支持所有标准键（WASD、箭头键、空格等）

---

### 示例 5：键盘控制相机 ⭐ NEW

演示如何使用键盘控制相机移动和旋转，支持多视口场景下的焦点切换。

**控制说明：**
- **WASD** - 前后左右移动
- **Q/E** - 上下移动
- **Shift** - 加速移动（3倍速）
- **鼠标拖拽** - 旋转相机视角
- **点击视口** - 切换键盘焦点

```svelte
<script>
  import { onMount, onDestroy } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  let bevy = null
  let ready = false
  let focusedViewport = 'main'
  let status = '初始化中...'

  // 视口元素引用
  let mainViewportRef = null
  let pipViewportRef = null

  onMount(async () => {
    try {
      // 创建 Bevy 集成
      bevy = await createBevyIntegration()
      ready = bevy.ready
      status = ready ? 'Bevy 就绪！' : 'Bevy 初始化中...'

      // 注册主视口
      if (mainViewportRef) {
        bevy.viewports.registerViewport('main', mainViewportRef)
        bevy.mouseInput.attachViewportMouseListeners('main', mainViewportRef)
        // 点击设置焦点
        mainViewportRef.addEventListener('click', () => {
          focusedViewport = 'main'
          bevy.input.setViewportFocus('main')
        })
      }

      // 注册 PIP 视口
      if (pipViewportRef) {
        bevy.viewports.registerViewport('pip', pipViewportRef)
        bevy.mouseInput.attachViewportMouseListeners('pip', pipViewportRef)
        pipViewportRef.addEventListener('click', () => {
          focusedViewport = 'pip'
          bevy.input.setViewportFocus('pip')
        })
      }

      // 附加全局键盘监听器
      bevy.input.attachKeyboardListeners()

      // 设置初始焦点
      await bevy.input.setViewportFocus('main')

      status = '准备就绪！使用 WASD 移动，Shift 加速，鼠标拖拽旋转'
    } catch (err) {
      status = `错误: ${err?.message || err?.toString() || '未知错误'}`
      console.error('[App] Bevy 初始化失败:', err)
    }
  })

  onDestroy(() => {
    if (bevy) {
      bevy.input.detachKeyboardListeners()
      bevy.mouseInput.detachAll()
      bevy.viewports.destroy()
    }
  })
</script>

<div class="container">
  <header>
    <h1>键盘控制相机演示</h1>
    <p class="status">{status}</p>
  </header>

  <div class="controls-info">
    <h3>控制说明</h3>
    <div class="control-grid">
      <div class="control-item">
        <span class="key">W</span>
        <span class="key">S</span>
        <span>前进 / 后退</span>
      </div>
      <div class="control-item">
        <span class="key">A</span>
        <span class="key">D</span>
        <span>左移 / 右移</span>
      </div>
      <div class="control-item">
        <span class="key">Q</span>
        <span class="key">E</span>
        <span>下降 / 上升</span>
      </div>
      <div class="control-item">
        <span class="key">Shift</span>
        <span>加速移动</span>
      </div>
      <div class="control-item">
        <span class="mouse">🖱️ 拖拽</span>
        <span>旋转视角</span>
      </div>
    </div>

    <div class="focus-info">
      <strong>当前焦点：</strong>
      <span class="focus-indicator">{focusedViewport}</span>
    </div>
    <p class="hint">点击视口切换焦点，只有焦点视口响应键盘输入</p>
  </div>

  <div class="viewport-grid">
    <!-- 主视口 -->
    <div class="viewport-container main">
      <h3>主视口 (main)</h3>
      <div
        bind:this={mainViewportRef}
        class="bevy-viewport {focusedViewport === 'main' ? 'focused' : ''}"
        style="width: 100%; height: 400px; background: transparent;"
      ></div>
    </div>

    <!-- PIP 视口 -->
    <div class="viewport-container pip">
      <h3>PIP 视口 (pip)</h3>
      <div
        bind:this={pipViewportRef}
        class="bevy-viewport {focusedViewport === 'pip' ? 'focused' : ''}"
        style="width: 200px; height: 150px; background: transparent;"
      ></div>
    </div>
  </div>
</div>

<style>
  :global(body) {
    background: transparent;
    margin: 0;
    padding: 0;
  }

  :global(html) {
    background: transparent;
  }

  .container {
    max-width: 1200px;
    margin: 0 auto;
    padding: 20px;
    font-family: system-ui, -apple-system, sans-serif;
    color: #eee;
    background: transparent;
  }

  header {
    text-align: center;
    margin-bottom: 20px;
  }

  header h1 {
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

  .controls-info {
    background: rgba(255, 255, 255, 0.05);
    padding: 20px;
    border-radius: 8px;
    margin-bottom: 20px;
  }

  .controls-info h3 {
    margin-top: 0;
    margin-bottom: 15px;
  }

  .control-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 15px;
    margin-bottom: 20px;
  }

  .control-item {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .key {
    display: inline-block;
    background: #1e293b;
    border: 1px solid #475569;
    border-radius: 4px;
    padding: 4px 8px;
    font-family: monospace;
    font-size: 12px;
    color: #f1f5f9;
    min-width: 28px;
    text-align: center;
  }

  .mouse {
    padding: 4px 8px;
    background: #1e293b;
    border: 1px solid #475569;
    border-radius: 4px;
    font-size: 14px;
  }

  .focus-info {
    margin-bottom: 10px;
    font-size: 16px;
  }

  .focus-indicator {
    color: #4ade80;
    font-weight: bold;
    font-family: monospace;
    padding: 2px 8px;
    background: rgba(74, 222, 128, 0.1);
    border-radius: 4px;
  }

  .hint {
    margin: 0;
    font-size: 14px;
    color: #94a3b8;
  }

  .viewport-grid {
    display: grid;
    grid-template-columns: 1fr 220px;
    gap: 20px;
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
    transition: border-color 0.2s;
  }

  .bevy-viewport.focused {
    border-color: #4ade80;
    box-shadow: 0 0 10px rgba(74, 222, 128, 0.3);
  }
</style>
```

**后端实现** (在你的 Bevy 插件中)：

```rust
// 在 src-tauri/src/bevy_plugin/keyboard_camera.rs

use bevy::prelude::*;
use bevy::input::keyboard::KeyCode;
use tauri_plugin_bevy::{ViewportInputState, ViewportId, EditorCamera};

/// 移动速度（单位/秒）
const MOVE_SPEED: f32 = 5.0;

/// 加速倍数
const SPRINT_MULTIPLIER: f32 = 3.0;

/// 键盘控制相机标记组件
#[derive(Component)]
pub struct KeyboardControlled {
    pub speed: f32,
    pub enable_rotation: bool,
}

impl Default for KeyboardControlled {
    fn default() -> Self {
        Self {
            speed: MOVE_SPEED,
            enable_rotation: true,
        }
    }
}

/// 键盘移动相机系统
pub fn move_keyboard_controlled_cameras(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    input_state: Res<ViewportInputState>,
    mut cameras: Query<(&ViewportId, &mut Transform, &KeyboardControlled)>,
) {
    let dt = time.delta_secs();
    let focused_viewport = input_state.get_keyboard_focus();

    // 获取加速状态
    let speed_boost = if keyboard.pressed(KeyCode::ShiftLeft)
        || keyboard.pressed(KeyCode::ShiftRight) {
        SPRINT_MULTIPLIER
    } else {
        1.0
    };

    for (viewport_id, mut transform, controller) in cameras.iter_mut() {
        // 只有焦点的视口才响应键盘
        if focused_viewport.map(|v| v != &viewport_id.0).unwrap_or(true) {
            continue;
        }

        // 计算移动方向
        let mut move_dir = Vec3::ZERO;
        if keyboard.pressed(KeyCode::KeyW) { move_dir.z -= 1.0; }
        if keyboard.pressed(KeyCode::KeyS) { move_dir.z += 1.0; }
        if keyboard.pressed(KeyCode::KeyA) { move_dir.x -= 1.0; }
        if keyboard.pressed(KeyCode::KeyD) { move_dir.x += 1.0; }
        if keyboard.pressed(KeyCode::KeyQ) { move_dir.y -= 1.0; }
        if keyboard.pressed(KeyCode::KeyE) { move_dir.y += 1.0; }

        if move_dir != Vec3::ZERO {
            let forward_flat = Vec3::new(transform.forward().x, 0.0, transform.forward().z).normalize();
            let right = transform.right();
            let up = transform.up();

            let movement = forward_flat * move_dir.z + right * move_dir.x + up * move_dir.y;
            transform.translation += movement.normalize() * controller.speed * speed_boost * dt;
        }
    }
}
```

**功能**:
- ✓ WASD 水平移动相机
- ✓ Q/E 垂直移动相机
- ✓ Shift 加速移动
- ✓ 鼠标拖拽旋转视角
- ✓ 多视口焦点切换
- ✓ 只有焦点视口响应键盘输入

---

### 示例 7：自定义相机配置

演示如何为不同视口配置不同的相机预设。

```svelte
<script>
  import { onMount } from 'svelte'
  import { createBevyIntegration } from 'tauri-plugin-bevy-api'

  let bevy = null
  let ready = false
  let viewports = []

  // 可用的相机预设
  const cameraPresets = [
    { id: 'front', name: 'Front View', preset: 'front' },
    { id: 'top', name: 'Top Down', preset: 'top_down' },
    { id: 'side', name: 'Side View', preset: 'side' },
    { id: 'iso', name: 'Isometric', preset: 'isometric' },
    { id: 'corner', name: 'Corner', preset: 'corner' }
  ]

  onMount(async () => {
    try {
      bevy = await createBevyIntegration()
      ready = bevy.ready

      // 为每个预设创建一个视口
      cameraPresets.forEach(preset => {
        viewports = [...viewports, {
          id: preset.id,
          name: preset.name,
          element: null,
          preset: preset.preset
        }]
      })

      // 等待 DOM 更新后注册视口
      setTimeout(() => {
        viewports.forEach(viewport => {
          if (viewport.element) {
            bevy.viewports.registerViewport(viewport.id, viewport.element)
          }
        })
      }, 0)
    } catch (e) {
      console.error('Failed to initialize Bevy:', e)
    }

    return () => {
      if (bevy) {
        bevy.viewports.destroy()
      }
    }
  })
</script>

<div class="container">
  <div class="header">
    <h1>Custom Camera Configurations</h1>
    {#if ready}
      <span class="badge success">✓ {viewports.length} Camera Presets</span>
    {:else}
      <span class="badge loading">Loading...</span>
    {/if}
  </div>

  <div class="intro">
    <p>Each viewport uses a different camera preset to show the same scene from various angles.</p>
  </div>

  <div class="viewport-grid">
    {#each viewports as viewport (viewport.id)}
      <div class="viewport-card">
        <div class="viewport-header">
          <span class="name">{viewport.name}</span>
          <span class="preset">{viewport.preset}</span>
        </div>
        <div bind:this={viewport.element} class="viewport-content"></div>
      </div>
    {/each}
  </div>

  <div class="info-panel">
    <h3>Available Camera Presets</h3>
    <div class="preset-list">
      {#each cameraPresets as preset}
        <div class="preset-item">
          <strong>{preset.name}</strong> (<code>{preset.preset}</code>)
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .container {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 1rem;
    gap: 1rem;
    background: #0f172a;
    color: #e2e8f0;
    overflow-y: auto;
  }

  .header {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .header h1 {
    margin: 0;
    font-size: 1.5rem;
  }

  .badge {
    padding: 0.25rem 0.75rem;
    border-radius: 999px;
    font-size: 0.875rem;
    font-weight: 500;
  }

  .badge.success {
    background: #10b981;
    color: white;
  }

  .badge.loading {
    background: #f59e0b;
    color: white;
  }

  .intro {
    padding: 0.75rem;
    background: #1e293b;
    border-radius: 0.5rem;
    font-size: 0.875rem;
  }

  .viewport-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 1rem;
  }

  .viewport-card {
    display: flex;
    flex-direction: column;
    background: #1e293b;
    border-radius: 0.5rem;
    overflow: hidden;
    border: 2px solid #334155;
  }

  .viewport-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.5rem 0.75rem;
    background: #334155;
    font-size: 0.875rem;
  }

  .name {
    font-weight: 500;
  }

  .preset {
    font-family: monospace;
    padding: 0.125rem 0.375rem;
    background: #0f172a;
    border-radius: 0.25rem;
    font-size: 0.75rem;
    color: #94a3b8;
  }

  .viewport-content {
    height: 200px;
    background: #0f172a;
  }

  .info-panel {
    background: #1e293b;
    border-radius: 0.5rem;
    padding: 1rem;
  }

  .info-panel h3 {
    margin-top: 0;
    margin-bottom: 0.75rem;
    font-size: 1rem;
  }

  .preset-list {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 0.5rem;
  }

  .preset-item {
    padding: 0.5rem;
    background: #0f172a;
    border-radius: 0.25rem;
    font-size: 0.875rem;
  }

  code {
    background: #334155;
    padding: 0.125rem 0.25rem;
    border-radius: 0.25rem;
    font-family: monospace;
    font-size: 0.75rem;
    color: #cbd5e1;
  }
</style>
```

**相机预设说明**:
- `front` - 前视图，从正面观看
- `top_down` - 顶视图，从上方俯视
- `side` - 侧视图，从侧面观看
- `isometric` - 等轴测视图，2.5D 效果
- `corner` - 角落视图，对角线视角

**注意**: 相机预设需要在 Rust 端配置 `CameraConfigRegistry`。此示例假设插件已配置这些预设。

---

## 配置选项

### BevyPluginOptions

在 Rust 端初始化插件时可以配置选项。

```rust
use tauri_plugin_bevy::{init, BevyPluginOptions};

fn main() {
    tauri::Builder::default()
        .plugin(init_with_options(BevyPluginOptions {
            target_fps: 60,
            transparent: true,
            enable_event_loop_integration: true,
        }))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**配置选项**:

| 选项 | 类型 | 默认值 | 描述 |
|------|------|--------|------|
| `target_fps` | `u32` | 60 | 目标帧率 |
| `transparent` | `bool` | true | 窗口是否透明 |
| `enable_event_loop_integration` | `bool` | true | 是否启用事件循环集成 |
| `app_customizer` | `Option<SyncAppCustomizer>` | `None` | **应用自定义回调** ⭐ NEW |

### 性能优化设置

#### 批处理更新

`BevyViewportManager` 支持批量更新多个视口，减少 IPC 开销。

```typescript
const manager = new BevyViewportManager({
  useBatchUpdates: true  // 启用批处理（默认）
})
```

**优势**:
- 单次 IPC 调用更新多个视口
- 减少进程间通信开销
- 提高整体性能

#### 更新阈值

设置视口变化的最小阈值，避免频繁更新。

```typescript
const manager = new BevyViewportManager({
  updateThreshold: 0.001  // 0.1% 最小变化
})
```

**建议值**:
- `0.001` (0.1%) - 默认，适合大多数场景
- `0.005` (0.5%) - 较宽松，减少更新频率
- `0.01` (1%) - 最宽松，最低性能消耗

### 相机预设

插件提供了多个预定义的相机配置：

| 预设 | 描述 | 使用场景 |
|------|------|----------|
| `front` | 前视图 | 正面观察对象 |
| `top_down` | 顶视图 | 地图编辑器、战略游戏 |
| `side` | 侧视图 | 剖面视图 |
| `isometric` | 等轴测 | 2.5D 游戏 |
| `corner` | 角落视图 | 产品展示 |

### 窗口同步配置

自动窗口大小同步默认启用。配置说明：

```typescript
// BevyViewportManager 自动处理窗口大小同步
const manager = new BevyViewportManager()
await manager.init()

// 手动同步（通常不需要）
import { syncWindowSize } from 'tauri-plugin-bevy-api'
await syncWindowSize()
```

**同步时机**:
- 窗口调整大小时
- DPI 改变时
- 显示器配置变化时

---

## 故障排除

### 常见问题

#### ⚠️ 0. 看不到 3D 内容（最常见！）

**症状**:
- 应用运行正常，但看不到任何 3D 内容
- 只能看到前端 UI 背景
- 视口区域显示为黑色、白色或其他颜色

**可能原因**:
- **窗口未配置为透明** (最常见！)
- 前端 CSS 有背景色遮挡了 Bevy 渲染

**解决方案（必须全部完成）**:

**步骤 1**: 检查 Tauri 配置
```json
// src-tauri/tauri.conf.json
{
  "app": {
    "windows": [{
      "transparent": true  // ← 必须是 true
    }]
  }
}
```

**步骤 2**: 检查全局 CSS
```css
/* src/style.css */
:root {
  background-color: transparent;  /* ← 必须 */
}

html, body, #app {
  background: transparent;  /* ← 必须 */
}
```

**步骤 3**: 检查组件样式
```svelte
<style>
  :global(body) {
    background: transparent;  /* ← 必须 */
  }
  :global(html) {
    background: transparent;  /* ← 必须 */
  }
</style>
```

**步骤 4**: 检查视口元素
```svelte
<div
  class="bevy-viewport"
  style="background: transparent;"  /* ← 必须 */
></div>
```

**步骤 5**: 使用浏览器 DevTools 验证
1. 按 F12 打开 DevTools
2. 选择 Elements 标签
3. 检查 `body`、`html`、视口元素的 computed styles
4. 确认 `background` 是 `transparent`

**为什么需要透明？**
```
┌─────────────────────────────┐
│  前端 HTML/CSS (前层)       │ ← 如果不透明，会遮挡 Bevy
│  - 必须设置 background:     │
│    transparent              │
├─────────────────────────────┤
│  Bevy 3D 渲染 (后层)        │ ← Bevy 在这里渲染
│  - 相机、灯光、3D 对象      │
└─────────────────────────────┘
```

---

#### 1. Bevy 未初始化

**症状**:
- `isBevyReady()` 返回 `false`
- 调用 `setViewport()` 时出现错误
- 视口不显示任何内容

**可能原因**:
- 主窗口不存在
- `initBevy()` 未调用
- Bevy 初始化失败

**解决方案**:
```typescript
// 确保在 onMount 中初始化
import { onMount } from 'svelte'
import { createBevyIntegration } from 'tauri-plugin-bevy-api'

onMount(async () => {
  // 等待 DOM 完全挂载
  await new Promise(resolve => setTimeout(resolve, 100))

  const bevy = await createBevyIntegration()

  // 检查是否准备就绪
  if (!bevy.ready) {
    console.error('Bevy failed to initialize')
    return
  }

  // 现在可以安全使用
  bevy.viewports.registerViewport('main', element)
})
```

#### 2. 视口不渲染

**症状**:
- 视口区域空白或黑色
- 没有错误消息

**可能原因**:
- DOM 元素尺寸为 0
- 归一化坐标计算错误
- 相机未创建

**解决方案**:
```typescript
// 检查元素尺寸
const element = document.getElementById('viewport')
const rect = element.getBoundingClientRect()
console.log('Element size:', rect.width, 'x', rect.height)

if (rect.width === 0 || rect.height === 0) {
  console.error('Viewport element has no size')
  // 确保元素有明确的尺寸
  element.style.width = '100%'
  element.style.height = '100%'
}

// 检查视口配置
await setViewport({
  id: 'main',
  x: 0,
  y: 0,
  width: 1,
  height: 1
})
```

#### 3. 权限错误

**症状**:
- `"Command not found"` 或 `"not allowed"` 错误
- TypeScript 类型错误

**解决方案**:
1. 检查 `src-tauri/capabilities/default.json`:
```json
{
  "permissions": [
    "bevy:allow-init-bevy",
    "bevy:allow-set-viewport",
    "bevy:allow-update-frame"
    // ... 其他权限
  ]
}
```

2. 重新生成架构:
```bash
cd src-tauri
pnpm install
```

#### 4. 窗口调整大小后渲染错误

**症状**:
- 调整窗口大小时视口错位
- 渲染内容拉伸或压缩

**解决方案**:
```typescript
// 确保使用 Tauri 的窗口事件（而非浏览器 resize）
import { getCurrentWindow } from '@tauri-apps/api/window'

const tauriWindow = getCurrentWindow()
await tauriWindow.onResized(async () => {
  // BevyViewportManager 自动处理此情况
  // 如果未使用管理器，手动同步：
  await syncWindowSize()
})
```

#### 5. 性能问题

**症状**:
- 帧率低
- CPU/GPU 使用率高
- 应用卡顿

**解决方案**:
```typescript
// 1. 启用批处理更新
const manager = new BevyViewportManager({
  useBatchUpdates: true,
  updateThreshold: 0.005  // 提高阈值减少更新
})

// 2. 减少视口数量
// 只保留必要的视口

// 3. 降低目标帧率
// 在 Rust 端配置：
BevyPluginOptions {
    target_fps: 30,  // 从 60 降低到 30
    ..Default::default()
}
```

#### 6. 视口截断（元素部分在窗口外）⭐ 重要

**症状**:
- 窗口缩小后，视口内容被**缩放/挤压**而不是截断
- 鼠标点击位置与实际渲染内容不匹配
- 3D 对象看起来"变形"或"缩小"

**问题说明**:

当 Tauri 窗口缩小，导致视口 DOM 元素部分在窗口外时，3D 场景应该保持原始大小渲染，只显示可见部分（裁剪），而不是将内容缩放到可见区域。

**正确行为 vs 错误行为**:

```
┌─────────────────────────────────────────────────────────────┐
│                    错误行为（缩放）                          │
│                                                             │
│  窗口缩小后，整个场景被缩小到可见区域                         │
│  ┌──────────────────┐                                      │
│  │  缩小的场景       │ ← 内容被缩小，不正确                  │
│  │                  │                                      │
│  └──────────────────┘                                      │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│                    正确行为（裁剪）                          │
│                                                             │
│  窗口缩小后，场景保持原始大小，只显示可见部分                 │
│  ┌──────────────────────────────┐                          │
│  │         原始场景大小          │                          │
│  │  ┌──────────────────┐        │                          │
│  │  │  可见部分（裁剪） │        │ ← 只显示这部分            │
│  │  │                  │        │                          │
│  │  └──────────────────┘        │                          │
│  └──────────────────────────────┘                          │
└─────────────────────────────────────────────────────────────┘
```

**解决方案**:

插件已内置视口裁剪支持，使用 Bevy 的 `sub_camera_view` 功能：

1. **前端自动计算裁剪信息** (`BevyViewportManager` 会自动处理):

```typescript
// BevyViewportManager 自动处理裁剪
const bevy = await createBevyIntegration()

bevy.viewports.registerViewport('main', element)

// 当元素被窗口裁剪时，会自动计算：
// - originalWidth / originalHeight: 元素原始尺寸
// - clipOffsetX / clipOffsetY: 从左侧/顶部裁剪的部分
// - x, y, width, height: 可见区域的位置和大小
```

2. **后端使用 sub_camera_view 渲染**:

```rust
// Bevy 内部处理（用户无需关心）
if viewport.is_clipped() {
    camera.sub_camera_view = Some(SubCameraView {
        full_size: original_element_size,  // 原始元素大小
        offset: clipped_portion,           // 裁剪偏移
        size: visible_area_size,           // 可见区域大小
    });
}
```

**测试裁剪功能**:

1. 启动应用并显示一个 3D 视口
2. 缩小 Tauri 窗口，使视口元素部分在窗口外
3. 检查：
   - ✅ 3D 对象应该被裁剪（不是缩小）
   - ✅ 可见部分的对象保持原始大小
   - ✅ 鼠标点击位置准确

**如果出现问题**:

```typescript
// 手动检查裁剪配置
const element = document.getElementById('viewport')
const rect = element.getBoundingClientRect()

console.log('Element rect:', rect)
console.log('Window size:', window.innerWidth, window.innerHeight)

// 计算可见区域
const visibleLeft = Math.max(0, rect.left)
const visibleTop = Math.max(0, rect.top)
const visibleRight = Math.min(window.innerWidth, rect.right)
const visibleBottom = Math.min(window.innerHeight, rect.bottom)

console.log('Visible area:', {
    left: visibleLeft,
    top: visibleTop,
    width: visibleRight - visibleLeft,
    height: visibleBottom - visibleTop,
})

// 如果可见区域小于元素区域，说明发生了裁剪
if (visibleRight - visibleLeft < rect.width ||
    visibleBottom - visibleTop < rect.height) {
    console.log('Viewport is clipped!')
}
```

### 调试技巧

#### 启用调试日志

```bash
# Windows PowerShell
$env:RUST_LOG="debug"

# Windows CMD
set RUST_LOG=debug

# Linux/macOS
export RUST_LOG=debug

# 然后运行
pnpm tauri dev
```

#### 浏览器控制台

```javascript
// 检查 Bevy 状态
import { isBevyReady, getViewportCount, listViewports } from 'tauri-plugin-bevy-api'

console.log('Bevy ready:', await isBevyReady())
console.log('Viewport count:', await getViewportCount())
console.log('Viewport IDs:', await listViewports())

// 检查 DOM 元素
const element = document.getElementById('viewport')
console.log('Element:', element)
console.log('Bounding rect:', element?.getBoundingClientRect())
```

#### Bevy 日志

插件使用 `eprintln!` 输出调试信息：

- `[BEVY DEBUG]` - 信息性消息
- `[BEVY ERROR]` - 错误消息

查看终端输出中的这些消息。

### 性能问题

#### 帧率监控

```rust
// 在 bevy_runtime.rs 中启用
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;

app.add_plugins(FrameTimeDiagnosticsPlugin::default());
```

#### 内存分析

使用平台特定工具：
- **Windows**: Visual Studio Diagnostic Tools
- **macOS**: Instruments
- **Linux**: Valgrind massif

```bash
# Linux 示例
valgrind --tool=massif path/to/app
```

### 平台特定问题

#### Windows

**问题**: 窗口闪烁
**解决方案**: 禁用窗口透明
```rust
BevyPluginOptions {
    transparent: false,
    ..Default::default()
}
```

#### macOS

**问题**: Retina 显示器模糊
**解决方案**: 确保正确处理 DPI
```typescript
// BevyViewportManager 自动处理 DPI
// 确保使用归一化坐标
```

#### Linux

**问题**: Wayland 兼容性
**解决方案**: 使用 X11 后端
```bash
export GDK_BACKEND=x11
pnpm tauri dev
```

---

## 高级主题

### 自定义 Bevy 应用 ⭐ 更新

插件核心只负责窗口同步和交互事件注入。**3D 场景由应用自行创建**。

#### 使用 `with_app_customizer()` 注册自定义插件

在 Rust 端通过回调函数注册你的 Bevy 插件：

```rust
use tauri_plugin_bevy::{init_with_options, BevyPluginOptions};
use bevy::prelude::*;

fn main() {
    tauri::Builder::default()
        .plugin(init_with_options(
            BevyPluginOptions::default()
                .with_app_customizer(|app: &mut App| {
                    // 在这里注册你的 Bevy 插件
                    app.add_plugins(MyCustomPlugin);
                    app.add_startup_system(setup_my_scene);
                })
        ))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**重要约束**:
- Bevy 0.18 **不支持运行时动态插件**
- `with_app_customizer()` 回调在 `app.finish()` **之前**调用
- 这是添加自定义插件的**唯一时机**

#### 创建自定义 Bevy 插件

在你的应用中创建标准的 Bevy Plugin：

```rust
// src-tauri/src/my_plugin.rs
use bevy::prelude::*;

pub struct MyScenePlugin;

impl Plugin for MyScenePlugin {
    fn build(&self, app: &mut App) {
        // 注册启动系统
        app.add_systems(Startup, setup_scene);

        // 注册更新系统
        app.add_systems(Update, my_animation_system);
    }
}

fn setup_scene(mut commands: Commands) {
    // 创建你的 3D 场景
    commands.spawn((
        Mesh3d(default()),
        MeshMaterial3d(Color::WHITE),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

fn my_animation_system(time: Res<Time>) {
    // 你的动画逻辑
}
```

然后在 `main.rs` 中注册：

```rust
mod my_plugin;

tauri_plugin_bevy::init_with_options(
    BevyPluginOptions::default()
        .with_app_customizer(|app: &mut App| {
            app.add_plugins(my_plugin::MyScenePlugin);
        })
)
```

#### 完整示例：Demo 场景插件

查看 `examples/tauri-app/src-tauri/src/bevy_plugin/` 获取完整的示例：

```
examples/tauri-app/src-tauri/src/bevy_plugin/
├── mod.rs
├── plugin.rs       # DemoScenePlugin 实现
└── demo_scene.rs  # 场景创建逻辑
```

### 扩展插件

### 贡献指南

欢迎贡献！请遵循以下步骤：

1. Fork 项目
2. 创建功能分支
3. 提交更改
4. 推送到分支
5. 创建 Pull Request

**代码规范**:
- Rust: `rustfmt` 和 `clippy`
- TypeScript: ESLint 和 Prettier

### 性能最佳实践

#### 1. 批量操作

```typescript
// ✓ 好 - 批量更新
await setViewportsBatch([
  { id: 'v1', x: 0, y: 0, width: 0.5, height: 1 },
  { id: 'v2', x: 0.5, y: 0, width: 0.5, height: 1 }
])

// ✗ 差 - 多次单独调用
await setViewport({ id: 'v1', x: 0, y: 0, width: 0.5, height: 1 })
await setViewport({ id: 'v2', x: 0.5, y: 0, width: 0.5, height: 1 })
```

#### 2. 节流更新

```typescript
// BevyViewportManager 自动节流
// 避免手动频繁调用 setViewport
```

#### 3. 最小化视口数量

只创建必要的视口。每个视口都会增加渲染开销。

#### 4. 使用归一化坐标

```typescript
// ✓ 好 - 归一化坐标，DPI 独立
{ x: 0.5, y: 0, width: 0.5, height: 1 }

// ✗ 差 - 物理像素，DPI 相关
{ x: 960, y: 0, width: 960, height: 1080 }
```

---

## 总结

本用户手册涵盖了 Tauri Plugin Bevy 的所有主要功能和用法：

- ✅ **快速开始** - 5 分钟上手指南
- ✅ **安装指南** - 详细的安装步骤
- ✅ **核心概念** - 理解多视口渲染原理
- ✅ **API 参考** - 完整的 API 文档
- ✅ **使用示例** - 5 个实际可运行的示例
- ✅ **配置选项** - 性能优化和自定义
- ✅ **故障排除** - 常见问题和解决方案
- ✅ **高级主题** - 扩展和贡献指南

### 下一步

- 查看 [CLAUDE.md](CLAUDE.md) 了解开发者指南
- 查看 [TESTING.md](TESTING.md) 了解测试策略
- 访问 [GitHub 仓库](https://github.com/your-repo/tauri-plugin-bevy) 查看源代码
- 报告问题或贡献代码

### 获取帮助

- GitHub Issues: 报告 bug
- GitHub Discussions: 提问和讨论
- 文档: 查看最新文档

**祝你使用愉快！** 🚀
