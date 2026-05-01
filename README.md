# EverComment

> 全局 AI 批注工具 · macOS · Rust + Tauri v2  
> System-wide AI annotation tool for macOS, built with Rust + Tauri v2

**像 Figma 的评论工具，但作用于整个操作系统。**  
*Like Figma's comment tool, but system-wide.*

---

## 功能 · Features

| 功能 | Feature |
|------|---------|
| `Cmd+Shift+C` 全局快捷键进入批注模式 | Global hotkey to enter annotation mode |
| 自动抓取选中文字（Accessibility API）| Auto-capture selected text via Accessibility API |
| 按 `B` 画框模式，支持多个框同时发送 | Press `B` for multi-box mode |
| 截取框选区域截图发给 AI | Screenshots of selected regions sent to AI |
| 流式 AI 回复气泡（SSE）| Streaming AI response bubble via SSE |
| 支持 Claude / GPT-4o / Gemini | Claude / GPT-4o / Gemini backends |
| 配置文件热加载 | Config file hot-reload |

---

## 使用说明 · Usage

### 文字批注模式

1. 在任意 App（浏览器、文档、终端等）中**选中一段文字**
2. 按 `Cmd+Shift+C`
3. 气泡自动出现在鼠标附近，输入问题后按 `Enter` 发送
4. AI 流式回复显示在气泡内
5. 按 `ESC` 或再次按 `Cmd+Shift+C` 退出

### 画框批注模式

1. 按 `Cmd+Shift+C` 进入批注模式
2. 再按 `B` 切换到画框模式，屏幕变暗并出现十字光标
3. 拖拽鼠标画出一个或多个框（可画多个）
4. 画完后按 `Enter` 截图并发送给 AI
5. 在气泡中输入问题，`ESC` 取消

### Text Annotation Mode

1. **Select any text** in any app (browser, editor, terminal, etc.)
2. Press `Cmd+Shift+C`
3. A bubble appears near your cursor — type your question and press `Enter`
4. AI streams the response into the bubble
5. Press `ESC` or `Cmd+Shift+C` again to dismiss

### Box Annotation Mode

1. Press `Cmd+Shift+C` to enter annotation mode
2. Press `B` to switch to box mode — screen dims with a crosshair cursor
3. Drag to draw one or more boxes over any content
4. Press `Enter` to capture screenshots and send to AI
5. Type your question in the bubble; `ESC` to cancel

---

## 安装方法 · Installation

### 方法一：下载预构建版本（推荐）

前往 [Releases](https://github.com/Miraclemin/evercomment/releases) 页面，下载最新的 `.dmg` 文件，打开后拖入 `Applications` 文件夹即可。

*Go to the [Releases](https://github.com/Miraclemin/evercomment/releases) page, download the latest `.dmg`, open it and drag EverComment to Applications.*

### 方法二：从源码构建

见下方「部署 & 构建指南」。

---

## 部署 & 构建指南 · Build & Deployment Guide

### 第一步：安装前置依赖

#### Rust

```bash
# 安装 Rust 工具链 · Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# 验证 · Verify
rustc --version   # rustc 1.78+
cargo --version
```

#### Tauri CLI

```bash
cargo install tauri-cli --version "^2"

# 验证 · Verify
cargo tauri --version
```

#### Xcode Command Line Tools（macOS 必须）

```bash
xcode-select --install
```

### 第二步：克隆仓库

```bash
git clone https://github.com/Miraclemin/evercomment.git
cd evercomment
```

### 第三步：配置 API Key

**首次运行前**需要创建配置文件：

```bash
mkdir -p ~/Library/Application\ Support/evercomment
cat > ~/Library/Application\ Support/evercomment/config.toml << 'EOF'
[hotkey]
trigger     = "CmdOrCtrl+Shift+C"
box_mode_key = "b"

[ai]
default = "claude"   # 可选: "claude" | "openai" | "gemini"

[providers.claude]
api_key = "sk-ant-你的密钥"
model   = "claude-opus-4-7"

[providers.openai]
api_key = "sk-你的密钥"
model   = "gpt-4o"

[providers.gemini]
api_key = "AIza你的密钥"
model   = "gemini-2.0-flash"
EOF
```

*The config file is auto-created at `~/Library/Application Support/evercomment/config.toml` on first run. Edit it to set your API keys.*

### 第四步：开发模式运行

```bash
cargo tauri dev
```

> 开发模式下 WebView 支持右键检查元素，方便调试 UI。

### 第五步：生产构建

```bash
cargo tauri build
```

构建产物位于：

```
target/release/bundle/macos/EverComment.app   ← 直接运行
target/release/bundle/dmg/EverComment_*.dmg   ← 分发安装包
```

将 `.app` 拖入 `/Applications` 即可全局使用。

*Built artifacts are in `target/release/bundle/`. Drag the `.app` to `/Applications` for system-wide use.*

### macOS 权限授权（必须）

首次启动后，前往 **系统设置 → 隐私与安全性**，分别开启：

| 权限 | 用途 |
|------|------|
| **辅助功能 (Accessibility)** | 读取任意 App 中选中的文字 |
| **屏幕录制 (Screen Recording)** | 截取画框区域的屏幕内容 |

*After first launch, go to **System Settings → Privacy & Security** and enable both Accessibility and Screen Recording for EverComment.*

---

## 项目结构 · Project Structure

```
evercomment/
├── src/
│   ├── lib.rs               # Tauri commands & app state
│   ├── controller.rs        # State machine: Idle → TextMode / BoxMode → Bubble
│   ├── config.rs            # Config load/save (TOML)
│   ├── bubble.rs            # Bubble WebView window management
│   ├── ai/
│   │   ├── router.rs        # AI backend dispatcher
│   │   ├── claude.rs        # Anthropic Claude SSE client
│   │   ├── openai.rs        # OpenAI chat completions SSE
│   │   └── gemini.rs        # Google Gemini SSE
│   └── capture/
│       ├── accessibility.rs # Selected text via AXUIElement
│       └── screenshot.rs    # Screen region PNG capture
├── ui/
│   ├── overlay/             # Box drawing overlay (canvas-based)
│   │   ├── index.html
│   │   ├── overlay.css
│   │   └── overlay.js
│   └── bubble/              # AI chat bubble UI
│       ├── index.html
│       ├── bubble.css
│       └── bubble.js
├── tauri.conf.json
└── Cargo.toml
```

---

## 配置说明 · Configuration Reference

配置文件路径：`~/Library/Application Support/evercomment/config.toml`

```toml
[hotkey]
trigger      = "CmdOrCtrl+Shift+C"  # 主快捷键
box_mode_key = "b"                   # 切换画框模式的键

[ai]
default = "claude"   # 默认使用的 AI 后端

[providers.claude]
api_key = ""
model   = "claude-opus-4-7"

[providers.openai]
api_key = ""
model   = "gpt-4o"

[providers.gemini]
api_key = ""
model   = "gemini-2.0-flash"
```

---

## 常见问题 · FAQ

**Q: 快捷键没有反应？**  
A: 检查「系统设置 → 隐私与安全性 → 辅助功能」，确认 EverComment 已授权。

**Q: 画框截图全黑？**  
A: 检查「系统设置 → 隐私与安全性 → 屏幕录制」，确认 EverComment 已授权。

**Q: AI 无响应或报错？**  
A: 检查 `config.toml` 中对应后端的 `api_key` 是否填写正确。

**Q: The hotkey doesn't work?**  
A: Go to System Settings → Privacy & Security → Accessibility and ensure EverComment is enabled.

**Q: Box screenshots are black?**  
A: Go to System Settings → Privacy & Security → Screen Recording and ensure EverComment is enabled.

---

## License

MIT © 2025 Miraclemin
