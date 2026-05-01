# EverComment

> 全局 AI 批注工具 · macOS · Rust + Tauri v2  
> System-wide AI annotation tool for macOS, built with Rust + Tauri v2

---

## 简介 · Introduction

**中文**

EverComment 让你在 macOS 任意界面按下快捷键，选中文字或框选屏幕区域，然后向 AI 提问。像 Figma 的评论工具，但作用于整个操作系统。

**English**

EverComment lets you press a hotkey anywhere on macOS, select text or draw screen boxes, and ask AI questions about them. Think of it as Figma's comment tool, but system-wide.

---

## 功能 · Features

| 功能 | Feature |
|------|---------|
| `Cmd+Shift+C` 进入批注模式 | Enter annotation mode |
| 自动抓取选中文字（Accessibility API）| Auto-capture selected text |
| 按 `B` 切换画框模式，可画多个框 | Press `B` for box mode, draw multiple regions |
| 截图发给 AI | Screenshots sent to AI |
| 流式 AI 回复气泡 | Streaming AI response bubble |
| 支持 Claude / GPT-4o / Gemini | Claude / GPT-4o / Gemini backends |

---

## 构建指南 · Build Guide

### 前置依赖 · Prerequisites

**中文**

```bash
# 1. 安装 Rust（如已安装跳过）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# 2. 安装 Tauri CLI
cargo install tauri-cli --version "^2"

# 3. macOS 需要 Xcode Command Line Tools
xcode-select --install
```

**English**

```bash
# 1. Install Rust (skip if already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# 2. Install Tauri CLI
cargo install tauri-cli --version "^2"

# 3. macOS: Xcode Command Line Tools required
xcode-select --install
```

### 克隆 & 构建 · Clone & Build

```bash
# 开发模式 · Development
cd /Users/wanghanming1/evercomment
cargo tauri dev

# 生产构建 · Production build
cargo tauri build
# 输出 · Output: target/release/bundle/macos/EverComment.app
```

### 配置 API Key · Configure API Key

**中文**

首次运行后，配置文件自动生成于：

```
~/Library/Application Support/evercomment/config.toml
```

编辑该文件填入你的 API Key：

**English**

After first run, the config file is auto-generated at:

```
~/Library/Application Support/evercomment/config.toml
```

Edit it to fill in your API keys:

```toml
[ai]
default = "claude"   # 可选 · options: "claude" | "openai" | "gemini"

[providers.claude]
api_key = "sk-ant-..."
model   = "claude-opus-4-7"

[providers.openai]
api_key = "sk-..."
model   = "gpt-4o"

[providers.gemini]
api_key = "AIza..."
model   = "gemini-2.0-flash"
```

### macOS 权限 · macOS Permissions

**中文**

首次运行需要在 **系统设置 → 隐私与安全性** 中授权：
- **辅助功能（Accessibility）** — 读取选中文字
- **屏幕录制（Screen Recording）** — 截取框选区域

**English**

On first run, grant permissions in **System Settings → Privacy & Security**:
- **Accessibility** — required to read selected text
- **Screen Recording** — required to capture screen regions

---

## 使用方法 · Usage

**中文**

1. 启动 EverComment
2. 在任意 App 中选中文字，按 `Cmd+Shift+C`
   - 气泡自动出现，直接输入问题，回车发送
3. 或按 `Cmd+Shift+C` 后再按 `B`，进入画框模式
   - 拖拽画出一个或多个框，按 `Enter` 发送
   - `ESC` 取消
4. 再次按 `Cmd+Shift+C` 退出批注模式

**English**

1. Launch EverComment
2. Select text in any app, press `Cmd+Shift+C`
   - A bubble appears — type your question and press Enter
3. Or press `Cmd+Shift+C` then `B` for box mode
   - Drag to draw one or more boxes, press `Enter` to submit
   - `ESC` to cancel
4. Press `Cmd+Shift+C` again to exit annotation mode

---

## 项目结构 · Project Structure

```
evercomment/
├── src/
│   ├── lib.rs          # Tauri commands & state
│   ├── controller.rs   # State machine (Idle/TextMode/BoxMode/Bubble)
│   ├── config.rs       # Config load/save
│   ├── bubble.rs       # Bubble window management
│   ├── ai/
│   │   ├── router.rs   # AI backend router
│   │   ├── claude.rs   # Anthropic Claude SSE
│   │   ├── openai.rs   # OpenAI SSE
│   │   └── gemini.rs   # Google Gemini SSE
│   └── capture/
│       ├── accessibility.rs  # Selected text via AXUIElement
│       └── screenshot.rs     # Screen region capture
└── ui/
    ├── overlay/        # Box drawing overlay (canvas)
    └── bubble/         # AI chat bubble
```

---

## License

MIT
