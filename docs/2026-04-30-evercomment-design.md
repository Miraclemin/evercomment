# EverComment — macOS 全局 AI 批注工具设计文档

**日期**: 2026-04-30  
**状态**: 待实现

---

## 一、产品概述

EverComment 是一个 macOS 全局 AI 批注工具。用户在任意应用中按下快捷键进入 Comment Mode，通过选中文字或画框圈选屏幕区域，将上下文发送给可配置的 AI 模型（Claude / GPT-4o / Gemini 等），结果以气泡形式显示在选区旁。

核心设计原则：交互习惯完全对齐 Figma comment 工具，无学习成本。

---

## 二、交互模型

### 2.1 入口

全局快捷键 `Cmd+Shift+C` → 进入 Comment Mode（系统光标变为评论图标）。

### 2.2 Comment Mode 内部

```
Comment Mode
├── 默认：文字模式
│     拖拽选中任意 app 内文字（鼠标释放时自动触发）
│       → Accessibility API 提取选中文本
│       → 气泡出现在选区旁
│       → 用户输入问题 → Enter 发送 → AI 流式回答
│       → ESC 或点击外部关闭气泡
│       → 退出 Comment Mode
│
└── 按 B：画框模式
      拖拽画第 1 个框（截图暂存）
      拖拽画第 2 个框（截图暂存）
      ...可画任意多个框
      按 Enter → 所有框截图打包一次发送给 AI
      气泡出现在最后一个框旁
      → ESC 或点击外部关闭气泡
      → 退出 Comment Mode

ESC（任意时刻）→ 退出 Comment Mode，清除所有暂存框
```

### 2.3 气泡行为

- 单个气泡，问答完成后手动关闭或自动退出
- 支持流式输出（AI 边生成边显示）
- 气泡位置：紧贴选区/最后一个框的右下角，屏幕边缘时自动翻转方向

---

## 三、架构

```
┌─────────────────────────────────────────────────────┐
│                   EverComment（Tauri v2 App）         │
│                                                     │
│  ┌──────────┐   ┌──────────────┐   ┌─────────────┐ │
│  │ Hotkey   │   │ Comment Mode │   │ Bubble Mgr  │ │
│  │ Listener │──▶│ Controller   │──▶│ (WebView)   │ │
│  └──────────┘   └──────┬───────┘   └─────────────┘ │
│                        │                            │
│              ┌─────────┴──────────┐                 │
│              │                    │                 │
│       ┌──────▼──────┐    ┌───────▼──────┐          │
│       │ Text Mode   │    │  Box Mode    │          │
│       │ Accessibility│   │  Overlay +   │          │
│       │ API 文字提取  │   │  Screenshot  │          │
│       └──────┬───────┘   └───────┬──────┘          │
│              └─────────┬──────────┘                 │
│                        │                            │
│                 ┌──────▼──────┐                     │
│                 │  AI Router  │                     │
│                 │ Claude/GPT  │                     │
│                 │ /Gemini     │                     │
│                 └─────────────┘                     │
└─────────────────────────────────────────────────────┘
```

---

## 四、组件详解

### 4.1 Hotkey Listener
- crate: `tauri-plugin-global-shortcut`
- 监听 `Cmd+Shift+C`，触发 Comment Mode 开关
- 可在 config.toml 自定义

### 4.2 Comment Mode Controller
- 状态机：`Idle → TextMode / BoxMode → Bubble → Idle`
- 管理模式切换（默认 TextMode，按 B 切 BoxMode）
- ESC 任意时刻重置到 Idle

### 4.3 Text Mode — Accessibility 文字提取
- crate: `accessibility`（macOS AXUIElement API）
- 读取前台 app 当前选中文本及其坐标
- 任意 app 通用，需用户授权 Accessibility 权限

### 4.4 Box Mode — Overlay + Screenshot
- 全屏透明 Tauri 窗口作为 overlay（`always_on_top`，`decorations: false`）
- WebView Canvas 绘制框选 UI，屏幕变暗，已画框高亮显示
- crate: `screenshots` 抓取每个框的屏幕区域
- 多框截图暂存，Enter 键一次性打包发送

### 4.5 Bubble Manager
- 独立 Tauri WebView 窗口（`decorations: false`，`transparent: true`）
- 定位：计算选区/框坐标，贴右下角显示，边缘翻转
- 渲染：输入框 + 流式文字区域，毛玻璃风格
- 生命周期：ESC 或点击外部销毁

### 4.6 AI Router
- 读取 config.toml 中的 `default` 模型
- 统一接口，后端实现：
  - `claude.rs` — Anthropic API，支持 vision
  - `openai.rs` — OpenAI API，支持 vision
  - `gemini.rs` — Google Gemini API，支持 vision
- 全部支持 SSE 流式输出
- 文字模式：发送文本 + 问题
- 画框模式：发送 base64 截图数组 + 问题（multimodal）

---

## 五、数据流

### 文字模式
```
用户拖拽选中文字，鼠标释放
  → AXUIElement 读取文本 + 坐标
  → 创建 Bubble 窗口（定位在选区旁）
  → 用户输入问题
  → AI Router.send(text: 选中内容, question: 用户问题)
  → SSE 流式写入 Bubble
```

### 画框模式
```
用户画多个框
  → 每框截图暂存 Vec<Screenshot>
  → 用户按 Enter
  → 创建 Bubble 窗口（定位在最后一个框旁）
  → 用户输入问题
  → AI Router.send(images: [base64...], question: 用户问题)
  → SSE 流式写入 Bubble
```

---

## 六、配置文件

路径：`~/.config/evercomment/config.toml`

```toml
[hotkey]
trigger = "Cmd+Shift+C"
box_mode_key = "b"

[ai]
default = "claude"

[ai.claude]
api_key = "sk-ant-..."
model = "claude-opus-4-7"

[ai.openai]
api_key = "sk-..."
model = "gpt-4o"

[ai.gemini]
api_key = "..."
model = "gemini-2.0-flash"
```

---

## 七、文件结构

```
evercomment/
├── src/
│   ├── main.rs                  # Tauri app 入口，注册插件
│   ├── controller.rs            # Comment Mode 状态机
│   ├── capture/
│   │   ├── accessibility.rs     # 文字提取
│   │   └── screenshot.rs        # 区域截图
│   ├── ai/
│   │   ├── router.rs            # 统一路由接口
│   │   ├── claude.rs
│   │   ├── openai.rs
│   │   └── gemini.rs
│   ├── bubble.rs                # 气泡窗口管理
│   └── config.rs                # 配置读写
├── ui/
│   ├── overlay/
│   │   ├── index.html           # 框选 overlay UI
│   │   └── overlay.js           # Canvas 画框逻辑
│   └── bubble/
│       ├── index.html           # 气泡 UI
│       └── bubble.js            # 流式输出渲染
├── Cargo.toml
└── tauri.conf.json
```

---

## 八、权限要求（macOS）

| 权限 | 用途 |
|------|------|
| Accessibility | 读取任意 app 选中文字 |
| Screen Recording | 截图（画框模式） |

首次启动时引导用户授权，两项均需手动在系统偏好设置中开启。

---

## 九、分发方式

```bash
# Homebrew（长期目标）
brew install evercomment

# 当前阶段
cargo install --git https://github.com/user/evercomment
```

自启动：安装时写入 `~/.zshrc` 或注册 macOS LaunchAgent。
