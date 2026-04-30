# EverComment Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 构建 EverComment，一个 macOS Tauri v2 应用，用户在任意界面按全局热键进入 Comment Mode，选中文字或画框圈选区域后，AI 气泡显示在选区旁回答问题。

**Architecture:** Tauri v2 Rust 后端负责所有系统交互（热键、Accessibility API、截图、AI API 调用）；两个 WebView 窗口分别承担 overlay（画框）和 bubble（对话气泡）的 UI；`controller.rs` 中的状态机协调全流程。

**Tech Stack:** Rust, Tauri v2, tauri-plugin-global-shortcut, accessibility crate (macOS AX API), screenshots crate, reqwest + tokio (SSE 流式输出), objc2 + objc2-app-kit (NSWorkspace), HTML/CSS/JS (UI)

---

## 文件结构

```
evercomment/
├── src/
│   ├── main.rs                  # Tauri 入口，Builder 注册所有插件和 commands
│   ├── lib.rs                   # pub mod 导出
│   ├── controller.rs            # Comment Mode 状态机
│   ├── config.rs                # 读写 ~/.config/evercomment/config.toml
│   ├── capture/
│   │   ├── mod.rs
│   │   ├── accessibility.rs     # 提取前台 app 选中文字 + 坐标
│   │   └── screenshot.rs        # 抓取指定屏幕区域
│   ├── ai/
│   │   ├── mod.rs
│   │   ├── router.rs            # AiBackend trait + dispatch
│   │   ├── claude.rs            # Anthropic API SSE
│   │   ├── openai.rs            # OpenAI API SSE
│   │   └── gemini.rs            # Gemini API SSE
│   └── bubble.rs                # 气泡窗口的创建和定位
├── ui/
│   ├── overlay/
│   │   ├── index.html
│   │   ├── overlay.css
│   │   └── overlay.js           # Canvas 画框逻辑，Enter 触发截图
│   └── bubble/
│       ├── index.html
│       ├── bubble.css
│       └── bubble.js            # 问题输入 + 流式输出渲染
├── tests/
│   ├── config_test.rs
│   ├── controller_test.rs
│   └── ai_router_test.rs
├── Cargo.toml
├── tauri.conf.json
└── build.rs
```

---

## Task 1: 项目脚手架

**Files:**
- Create: `Cargo.toml`
- Create: `build.rs`
- Create: `tauri.conf.json`
- Create: `src/main.rs`
- Create: `src/lib.rs`

- [ ] **Step 1: 安装 Tauri CLI**

```bash
cargo install tauri-cli --version "^2"
```

预期输出：`Installed package tauri-cli v2.x.x`

- [ ] **Step 2: 在 evercomment 目录初始化 Tauri 项目**

```bash
cd /Users/wanghanming1/evercomment
cargo init --name evercomment
```

- [ ] **Step 3: 写入 Cargo.toml**

```toml
[package]
name = "evercomment"
version = "0.1.0"
edition = "2021"

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["macos-private-api"] }
tauri-plugin-global-shortcut = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json", "stream"] }
futures-util = "0.3"
screenshots = "0.8"
toml = "0.8"
accessibility = "0.1"
core-foundation = "0.9"
objc2 = "0.5"
objc2-app-kit = { version = "0.2", features = ["NSWorkspace", "NSRunningApplication"] }
objc2-foundation = "0.2"
anyhow = "1"
base64 = "0.22"

[profile.release]
panic = "abort"
codegen-units = 1
lto = true
opt-level = "s"
strip = true
```

- [ ] **Step 4: 写入 build.rs**

```rust
fn main() {
    tauri_build::build()
}
```

- [ ] **Step 5: 写入 tauri.conf.json**

```json
{
  "productName": "EverComment",
  "version": "0.1.0",
  "identifier": "com.evercomment.app",
  "build": {
    "frontendDist": "../ui"
  },
  "app": {
    "windows": [],
    "security": {
      "csp": null
    },
    "macOSPrivateApi": true
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": []
  }
}
```

- [ ] **Step 6: 写入 src/main.rs**

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    evercomment::run();
}
```

- [ ] **Step 7: 写入 src/lib.rs（空骨架）**

```rust
pub mod ai;
pub mod bubble;
pub mod capture;
pub mod config;
pub mod controller;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 8: 创建 UI 目录和占位文件**

```bash
mkdir -p ui/overlay ui/bubble
echo '<!DOCTYPE html><html><body>overlay</body></html>' > ui/overlay/index.html
echo '<!DOCTYPE html><html><body>bubble</body></html>' > ui/bubble/index.html
```

- [ ] **Step 9: 验证编译通过**

```bash
cargo build 2>&1 | tail -5
```

预期：`Finished dev` 或只有 warning，无 error。

- [ ] **Step 10: 提交**

```bash
git add -A
git commit -m "feat: scaffold Tauri v2 project"
```

---

## Task 2: Config 系统

**Files:**
- Create: `src/config.rs`
- Create: `tests/config_test.rs`

- [ ] **Step 1: 写测试**

```rust
// tests/config_test.rs
use evercomment::config::{AppConfig, AiConfig, HotkeyConfig};

#[test]
fn default_config_has_claude_as_default() {
    let cfg = AppConfig::default();
    assert_eq!(cfg.ai.default, "claude");
}

#[test]
fn config_serializes_and_deserializes() {
    let cfg = AppConfig::default();
    let toml_str = toml::to_string(&cfg).unwrap();
    let parsed: AppConfig = toml::from_str(&toml_str).unwrap();
    assert_eq!(parsed.hotkey.trigger, cfg.hotkey.trigger);
}
```

- [ ] **Step 2: 运行测试，确认失败**

```bash
cargo test config 2>&1 | tail -10
```

预期：`error[E0432]: unresolved import`

- [ ] **Step 3: 实现 src/config.rs**

```rust
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub hotkey: HotkeyConfig,
    pub ai: AiGlobalConfig,
    #[serde(default)]
    pub providers: HashMap<String, ProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub trigger: String,
    pub box_mode_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiGlobalConfig {
    pub default: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub api_key: String,
    pub model: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut providers = HashMap::new();
        providers.insert("claude".into(), ProviderConfig {
            api_key: String::new(),
            model: "claude-opus-4-7".into(),
        });
        providers.insert("openai".into(), ProviderConfig {
            api_key: String::new(),
            model: "gpt-4o".into(),
        });
        providers.insert("gemini".into(), ProviderConfig {
            api_key: String::new(),
            model: "gemini-2.0-flash".into(),
        });
        Self {
            hotkey: HotkeyConfig {
                trigger: "CmdOrCtrl+Shift+C".into(),
                box_mode_key: "b".into(),
            },
            ai: AiGlobalConfig {
                default: "claude".into(),
            },
            providers,
        }
    }
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("evercomment")
        .join("config.toml")
}

pub fn load() -> Result<AppConfig> {
    let path = config_path();
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("reading {}", path.display()))?;
    toml::from_str(&content).context("parsing config.toml")
}

pub fn save(cfg: &AppConfig) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = toml::to_string_pretty(cfg)?;
    fs::write(&path, content).context("writing config.toml")
}
```

- [ ] **Step 4: 在 Cargo.toml 添加 dirs 依赖**

在 `[dependencies]` 中加一行：
```toml
dirs = "5"
```

- [ ] **Step 5: 运行测试确认通过**

```bash
cargo test config 2>&1 | tail -5
```

预期：`test result: ok. 2 passed`

- [ ] **Step 6: 提交**

```bash
git add src/config.rs tests/config_test.rs Cargo.toml
git commit -m "feat: add config load/save with defaults"
```

---

## Task 3: Comment Mode 状态机

**Files:**
- Create: `src/controller.rs`
- Create: `tests/controller_test.rs`

- [ ] **Step 1: 写测试**

```rust
// tests/controller_test.rs
use evercomment::controller::{Controller, State};

#[test]
fn starts_idle() {
    let ctrl = Controller::new();
    assert_eq!(ctrl.state(), State::Idle);
}

#[test]
fn toggle_enters_text_mode() {
    let mut ctrl = Controller::new();
    ctrl.toggle();
    assert_eq!(ctrl.state(), State::TextMode);
}

#[test]
fn toggle_again_returns_to_idle() {
    let mut ctrl = Controller::new();
    ctrl.toggle();
    ctrl.toggle();
    assert_eq!(ctrl.state(), State::Idle);
}

#[test]
fn escape_resets_to_idle_from_any_state() {
    let mut ctrl = Controller::new();
    ctrl.toggle();                    // TextMode
    ctrl.switch_to_box_mode();        // BoxMode
    ctrl.escape();
    assert_eq!(ctrl.state(), State::Idle);
}

#[test]
fn switch_to_box_mode_only_from_text_mode() {
    let mut ctrl = Controller::new();
    ctrl.switch_to_box_mode();        // Idle → no-op
    assert_eq!(ctrl.state(), State::Idle);

    ctrl.toggle();                    // TextMode
    ctrl.switch_to_box_mode();        // BoxMode
    assert_eq!(ctrl.state(), State::BoxMode);
}

#[test]
fn enter_bubble_from_text_or_box() {
    let mut ctrl = Controller::new();
    ctrl.toggle();
    ctrl.enter_bubble();
    assert_eq!(ctrl.state(), State::Bubble);
}
```

- [ ] **Step 2: 运行测试，确认失败**

```bash
cargo test controller 2>&1 | tail -5
```

- [ ] **Step 3: 实现 src/controller.rs**

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Idle,
    TextMode,
    BoxMode,
    Bubble,
}

pub struct Controller {
    state: State,
}

impl Controller {
    pub fn new() -> Self {
        Self { state: State::Idle }
    }

    pub fn state(&self) -> State {
        self.state.clone()
    }

    pub fn toggle(&mut self) {
        self.state = match self.state {
            State::Idle => State::TextMode,
            _ => State::Idle,
        };
    }

    pub fn switch_to_box_mode(&mut self) {
        if self.state == State::TextMode {
            self.state = State::BoxMode;
        }
    }

    pub fn enter_bubble(&mut self) {
        if matches!(self.state, State::TextMode | State::BoxMode) {
            self.state = State::Bubble;
        }
    }

    pub fn escape(&mut self) {
        self.state = State::Idle;
    }
}
```

- [ ] **Step 4: 运行测试确认通过**

```bash
cargo test controller 2>&1 | tail -5
```

预期：`test result: ok. 6 passed`

- [ ] **Step 5: 提交**

```bash
git add src/controller.rs tests/controller_test.rs
git commit -m "feat: add Comment Mode state machine"
```

---

## Task 4: 全局热键注册

**Files:**
- Modify: `src/lib.rs`
- Create: `src/capture/mod.rs`（空）
- Create: `src/ai/mod.rs`（空）

- [ ] **Step 1: 更新 src/lib.rs，注册热键**

```rust
pub mod ai;
pub mod bubble;
pub mod capture;
pub mod config;
pub mod controller;

use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

pub struct AppState {
    pub controller: Mutex<controller::Controller>,
    pub config: Mutex<config::AppConfig>,
}

pub fn run() {
    let cfg = config::load().unwrap_or_default();

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState {
            controller: Mutex::new(controller::Controller::new()),
            config: Mutex::new(cfg),
        })
        .setup(|app| {
            register_hotkey(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn register_hotkey(app: &AppHandle) -> anyhow::Result<()> {
    let shortcut = Shortcut::new(Some(Modifiers::META | Modifiers::SHIFT), Code::KeyC);
    app.global_shortcut().on_shortcut(shortcut, |app, _shortcut, _event| {
        let state = app.state::<AppState>();
        let mut ctrl = state.controller.lock().unwrap();
        ctrl.toggle();
        let new_state = ctrl.state();
        drop(ctrl);
        match new_state {
            controller::State::TextMode => {
                // TODO Task 5: activate text mode overlay
                eprintln!("[EverComment] Entered TextMode");
            }
            controller::State::Idle => {
                eprintln!("[EverComment] Returned to Idle");
            }
            _ => {}
        }
    })?;
    Ok(())
}
```

- [ ] **Step 2: 创建空模块文件**

```bash
mkdir -p src/capture src/ai
echo 'pub mod accessibility;\npub mod screenshot;' > src/capture/mod.rs
echo 'pub mod router;\npub mod claude;\npub mod openai;\npub mod gemini;' > src/ai/mod.rs
touch src/capture/accessibility.rs src/capture/screenshot.rs
touch src/ai/router.rs src/ai/claude.rs src/ai/openai.rs src/ai/gemini.rs
touch src/bubble.rs
```

- [ ] **Step 3: 编译验证**

```bash
cargo build 2>&1 | grep -E "^error" | head -10
```

预期：无 error 行。

- [ ] **Step 4: 手动测试热键**

```bash
cargo run
```

打开后按 `Cmd+Shift+C`，终端应输出 `[EverComment] Entered TextMode`，再按输出 `[EverComment] Returned to Idle`。

- [ ] **Step 5: 提交**

```bash
git add src/
git commit -m "feat: register global hotkey Cmd+Shift+C"
```

---

## Task 5: Accessibility 文字提取

**Files:**
- Create: `src/capture/accessibility.rs`

- [ ] **Step 1: 实现文字提取（无需单元测试，依赖 macOS 运行时）**

```rust
// src/capture/accessibility.rs
use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct TextSelection {
    pub text: String,
    /// 选中文字在屏幕上的坐标 (x, y, width, height)，单位 pt
    pub bounds: (f64, f64, f64, f64),
}

/// 获取当前前台 app 中用户选中的文字及其屏幕坐标
pub fn get_selected_text() -> Result<TextSelection> {
    use accessibility::{AXUIElement, AXAttribute};
    use core_foundation::{
        base::TCFType,
        string::CFString,
        array::CFArray,
    };

    let pid = frontmost_pid()?;
    let app_element = AXUIElement::application(pid);

    let focused_attr = AXAttribute::new(&CFString::from_static_string("AXFocusedUIElement"));
    let focused: AXUIElement = app_element
        .attribute(&focused_attr)
        .context("no focused element")?;

    let text_attr = AXAttribute::new(&CFString::from_static_string("AXSelectedText"));
    let text: CFString = focused
        .attribute(&text_attr)
        .context("no selected text")?;
    let text = text.to_string();

    if text.is_empty() {
        anyhow::bail!("selection is empty");
    }

    // 获取选区范围
    let range_attr = AXAttribute::new(&CFString::from_static_string("AXSelectedTextRange"));
    let range_val = focused.attribute_value(&range_attr).context("no range")?;

    // 用参数化 attribute 获取 bounds
    let bounds_attr = CFString::from_static_string("AXBoundsForRange");
    let bounds = focused
        .parameterized_attribute(&AXAttribute::new(&bounds_attr), &range_val)
        .context("no bounds for range")?;

    // bounds 是 AXValueRef (CGRect)
    let rect = ax_value_to_rect(bounds)?;

    Ok(TextSelection {
        text,
        bounds: (rect.origin.x, rect.origin.y, rect.size.width, rect.size.height),
    })
}

fn frontmost_pid() -> Result<i32> {
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::MainThreadMarker;

    // NSWorkspace must be called on main thread in tests;
    // in production Tauri runs setup on main thread.
    let workspace = unsafe { NSWorkspace::sharedWorkspace() };
    let app = unsafe { workspace.frontmostApplication() }
        .context("no frontmost application")?;
    Ok(unsafe { app.processIdentifier() })
}

fn ax_value_to_rect(val: accessibility::AXValue) -> Result<core_graphics::geometry::CGRect> {
    use accessibility::AXValue;
    val.get_value::<core_graphics::geometry::CGRect>()
        .context("AXValue is not CGRect")
}
```

- [ ] **Step 2: 在 Cargo.toml 添加 core-graphics**

```toml
core-graphics = "0.23"
```

- [ ] **Step 3: 编译验证**

```bash
cargo build 2>&1 | grep "^error" | head -10
```

- [ ] **Step 4: 在系统偏好设置中授权 Accessibility**

`系统设置 → 隐私与安全 → 辅助功能` → 添加当前终端（Terminal/iTerm2/Ghostty）。

- [ ] **Step 5: 手动集成测试（写一个临时 bin）**

在 `src/bin/test_ax.rs`：
```rust
fn main() {
    match evercomment::capture::accessibility::get_selected_text() {
        Ok(sel) => println!("text={:?} bounds={:?}", sel.text, sel.bounds),
        Err(e) => eprintln!("error: {e}"),
    }
}
```

在任意 app 选中一段文字，然后：
```bash
cargo run --bin test_ax
```

预期输出：`text="选中的文字" bounds=(x, y, w, h)`

- [ ] **Step 6: 删除临时 bin，提交**

```bash
rm src/bin/test_ax.rs
git add src/capture/accessibility.rs Cargo.toml
git commit -m "feat: accessibility API text selection capture"
```

---

## Task 6: 截图捕获

**Files:**
- Create: `src/capture/screenshot.rs`

- [ ] **Step 1: 写测试**

```rust
// 在 src/capture/screenshot.rs 底部
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_with_zero_size_returns_error() {
        let result = capture_region(0.0, 0.0, 0.0, 0.0);
        assert!(result.is_err());
    }

    #[test]
    fn region_encodes_to_base64() {
        // 截取屏幕左上角 10x10
        let result = capture_region(0.0, 0.0, 10.0, 10.0);
        assert!(result.is_ok());
        let b64 = result.unwrap();
        assert!(!b64.is_empty());
        // base64 字符串只含合法字符
        assert!(b64.chars().all(|c| c.is_alphanumeric() || c == '+' || c == '/' || c == '='));
    }
}
```

- [ ] **Step 2: 运行测试，确认失败**

```bash
cargo test screenshot 2>&1 | tail -5
```

- [ ] **Step 3: 实现 src/capture/screenshot.rs**

```rust
use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use screenshots::Screen;

/// 截取屏幕区域，返回 base64 编码的 PNG
pub fn capture_region(x: f64, y: f64, width: f64, height: f64) -> Result<String> {
    if width <= 0.0 || height <= 0.0 {
        anyhow::bail!("region dimensions must be positive");
    }

    let screens = Screen::all().context("cannot enumerate screens")?;
    let screen = screens.into_iter().next().context("no screen found")?;

    let image = screen
        .capture_area(x as i32, y as i32, width as u32, height as u32)
        .context("capture_area failed")?;

    let png_bytes = image.to_png(None).context("PNG encoding failed")?;
    Ok(STANDARD.encode(&png_bytes))
}
```

- [ ] **Step 4: 运行测试确认通过**

```bash
cargo test screenshot 2>&1 | tail -5
```

预期：`test result: ok. 2 passed`

- [ ] **Step 5: 提交**

```bash
git add src/capture/screenshot.rs
git commit -m "feat: screen region capture with base64 PNG output"
```

---

## Task 7: AI Router + Claude 客户端

**Files:**
- Create: `src/ai/router.rs`
- Create: `src/ai/claude.rs`
- Create: `tests/ai_router_test.rs`

- [ ] **Step 1: 写测试**

```rust
// tests/ai_router_test.rs
use evercomment::ai::router::{AiRequest, ContentPart};

#[test]
fn request_with_text_only_has_no_images() {
    let req = AiRequest {
        question: "what is this?".into(),
        context_text: Some("some context".into()),
        images_b64: vec![],
    };
    assert!(req.images_b64.is_empty());
    assert!(req.context_text.is_some());
}

#[test]
fn request_with_images_has_no_text_context() {
    let req = AiRequest {
        question: "describe these".into(),
        context_text: None,
        images_b64: vec!["abc123".into()],
    };
    assert_eq!(req.images_b64.len(), 1);
    assert!(req.context_text.is_none());
}
```

- [ ] **Step 2: 运行测试，确认失败**

```bash
cargo test ai_router 2>&1 | tail -5
```

- [ ] **Step 3: 实现 src/ai/router.rs**

```rust
use anyhow::Result;
use futures_util::Stream;
use std::pin::Pin;

#[derive(Debug, Clone)]
pub struct AiRequest {
    pub question: String,
    /// 文字模式：选中的文字作为上下文
    pub context_text: Option<String>,
    /// 画框模式：每个框的 base64 PNG
    pub images_b64: Vec<String>,
}

pub type TokenStream = Pin<Box<dyn Stream<Item = Result<String>> + Send>>;

pub trait AiBackend: Send + Sync {
    fn stream(&self, req: AiRequest) -> impl std::future::Future<Output = Result<TokenStream>> + Send;
}

pub struct Router {
    pub backend_name: String,
    pub api_key: String,
    pub model: String,
}

impl Router {
    pub async fn stream(&self, req: AiRequest) -> Result<TokenStream> {
        match self.backend_name.as_str() {
            "claude" => super::claude::stream(req, &self.api_key, &self.model).await,
            "openai" => super::openai::stream(req, &self.api_key, &self.model).await,
            "gemini" => super::gemini::stream(req, &self.api_key, &self.model).await,
            other => anyhow::bail!("unknown backend: {other}"),
        }
    }
}
```

- [ ] **Step 4: 实现 src/ai/claude.rs**

```rust
use anyhow::{Context, Result};
use futures_util::{Stream, StreamExt};
use reqwest::Client;
use serde_json::{json, Value};
use std::pin::Pin;

use super::router::{AiRequest, TokenStream};

pub async fn stream(req: AiRequest, api_key: &str, model: &str) -> Result<TokenStream> {
    let client = Client::new();

    // 构建 messages content
    let mut content: Vec<Value> = vec![];

    if let Some(text) = &req.context_text {
        content.push(json!({
            "type": "text",
            "text": format!("Context:\n{text}")
        }));
    }

    for b64 in &req.images_b64 {
        content.push(json!({
            "type": "image",
            "source": {
                "type": "base64",
                "media_type": "image/png",
                "data": b64
            }
        }));
    }

    content.push(json!({
        "type": "text",
        "text": &req.question
    }));

    let body = json!({
        "model": model,
        "max_tokens": 1024,
        "stream": true,
        "messages": [{"role": "user", "content": content}]
    });

    let response = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .context("sending request to Anthropic")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("Anthropic API error {status}: {body}");
    }

    let byte_stream = response.bytes_stream();
    let token_stream = byte_stream.filter_map(|chunk| async move {
        let chunk = chunk.ok()?;
        let text = String::from_utf8(chunk.to_vec()).ok()?;
        // SSE 格式：每行 "data: {...}"
        for line in text.lines() {
            if let Some(json_str) = line.strip_prefix("data: ") {
                if json_str == "[DONE]" {
                    return None;
                }
                if let Ok(val) = serde_json::from_str::<Value>(json_str) {
                    if let Some(token) = val
                        .get("delta")
                        .and_then(|d| d.get("text"))
                        .and_then(|t| t.as_str())
                    {
                        return Some(Ok(token.to_string()));
                    }
                }
            }
        }
        None
    });

    Ok(Box::pin(token_stream))
}
```

- [ ] **Step 5: 运行测试确认通过**

```bash
cargo test ai_router 2>&1 | tail -5
```

预期：`test result: ok. 2 passed`

- [ ] **Step 6: 提交**

```bash
git add src/ai/ tests/ai_router_test.rs
git commit -m "feat: AI router + Claude streaming client"
```

---

## Task 8: OpenAI + Gemini 客户端

**Files:**
- Modify: `src/ai/openai.rs`
- Modify: `src/ai/gemini.rs`

- [ ] **Step 1: 实现 src/ai/openai.rs**

```rust
use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use serde_json::{json, Value};

use super::router::{AiRequest, TokenStream};

pub async fn stream(req: AiRequest, api_key: &str, model: &str) -> Result<TokenStream> {
    let client = Client::new();

    let mut parts: Vec<Value> = vec![];

    if let Some(text) = &req.context_text {
        parts.push(json!({"type": "text", "text": format!("Context:\n{text}")}));
    }

    for b64 in &req.images_b64 {
        parts.push(json!({
            "type": "image_url",
            "image_url": {"url": format!("data:image/png;base64,{b64}")}
        }));
    }

    parts.push(json!({"type": "text", "text": &req.question}));

    let body = json!({
        "model": model,
        "stream": true,
        "messages": [{"role": "user", "content": parts}]
    });

    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .context("sending request to OpenAI")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("OpenAI API error {status}: {body}");
    }

    let byte_stream = response.bytes_stream();
    let token_stream = byte_stream.filter_map(|chunk| async move {
        let chunk = chunk.ok()?;
        let text = String::from_utf8(chunk.to_vec()).ok()?;
        for line in text.lines() {
            if let Some(json_str) = line.strip_prefix("data: ") {
                if json_str == "[DONE]" { return None; }
                if let Ok(val) = serde_json::from_str::<Value>(json_str) {
                    if let Some(token) = val
                        .pointer("/choices/0/delta/content")
                        .and_then(|t| t.as_str())
                    {
                        return Some(Ok(token.to_string()));
                    }
                }
            }
        }
        None
    });

    Ok(Box::pin(token_stream))
}
```

- [ ] **Step 2: 实现 src/ai/gemini.rs**

```rust
use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use serde_json::{json, Value};

use super::router::{AiRequest, TokenStream};

pub async fn stream(req: AiRequest, api_key: &str, model: &str) -> Result<TokenStream> {
    let client = Client::new();
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{model}:streamGenerateContent?key={api_key}&alt=sse"
    );

    let mut parts: Vec<Value> = vec![];

    if let Some(text) = &req.context_text {
        parts.push(json!({"text": format!("Context:\n{text}")}));
    }

    for b64 in &req.images_b64 {
        parts.push(json!({
            "inline_data": {"mime_type": "image/png", "data": b64}
        }));
    }

    parts.push(json!({"text": &req.question}));

    let body = json!({"contents": [{"parts": parts}]});

    let response = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .context("sending request to Gemini")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("Gemini API error {status}: {body}");
    }

    let byte_stream = response.bytes_stream();
    let token_stream = byte_stream.filter_map(|chunk| async move {
        let chunk = chunk.ok()?;
        let text = String::from_utf8(chunk.to_vec()).ok()?;
        for line in text.lines() {
            if let Some(json_str) = line.strip_prefix("data: ") {
                if let Ok(val) = serde_json::from_str::<Value>(json_str) {
                    if let Some(token) = val
                        .pointer("/candidates/0/content/parts/0/text")
                        .and_then(|t| t.as_str())
                    {
                        return Some(Ok(token.to_string()));
                    }
                }
            }
        }
        None
    });

    Ok(Box::pin(token_stream))
}
```

- [ ] **Step 3: 编译验证**

```bash
cargo build 2>&1 | grep "^error" | head -10
```

- [ ] **Step 4: 提交**

```bash
git add src/ai/openai.rs src/ai/gemini.rs
git commit -m "feat: add OpenAI and Gemini streaming clients"
```

---

## Task 9: Overlay UI（画框模式）

**Files:**
- Create: `ui/overlay/index.html`
- Create: `ui/overlay/overlay.css`
- Create: `ui/overlay/overlay.js`

- [ ] **Step 1: 实现 ui/overlay/index.html**

```html
<!DOCTYPE html>
<html>
<head>
  <meta charset="UTF-8">
  <link rel="stylesheet" href="overlay.css">
</head>
<body>
  <canvas id="canvas"></canvas>
  <div id="hint">拖拽画框 · 可画多个 · Enter 发送 · ESC 取消</div>
  <script src="overlay.js"></script>
</body>
</html>
```

- [ ] **Step 2: 实现 ui/overlay/overlay.css**

```css
* { margin: 0; padding: 0; box-sizing: border-box; }
body {
  width: 100vw; height: 100vh;
  background: rgba(0, 0, 0, 0.35);
  cursor: crosshair;
  user-select: none;
}
#canvas { position: absolute; top: 0; left: 0; width: 100%; height: 100%; }
#hint {
  position: fixed; bottom: 24px; left: 50%; transform: translateX(-50%);
  background: rgba(0,0,0,0.7); color: #fff;
  padding: 6px 16px; border-radius: 20px;
  font: 13px/1.4 -apple-system, sans-serif;
  pointer-events: none;
}
```

- [ ] **Step 3: 实现 ui/overlay/overlay.js**

```javascript
const { invoke, event } = window.__TAURI__;
const canvas = document.getElementById('canvas');
const ctx = canvas.getContext('2d');

canvas.width = window.innerWidth;
canvas.height = window.innerHeight;

const boxes = [];
let drawing = false;
let startX = 0, startY = 0, curX = 0, curY = 0;

function redraw() {
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  for (const b of boxes) {
    ctx.strokeStyle = '#4A9EFF';
    ctx.lineWidth = 2;
    ctx.strokeRect(b.x, b.y, b.w, b.h);
    ctx.fillStyle = 'rgba(74, 158, 255, 0.08)';
    ctx.fillRect(b.x, b.y, b.w, b.h);
  }
  if (drawing) {
    const w = curX - startX, h = curY - startY;
    ctx.strokeStyle = '#4A9EFF';
    ctx.lineWidth = 2;
    ctx.strokeRect(startX, startY, w, h);
    ctx.fillStyle = 'rgba(74, 158, 255, 0.08)';
    ctx.fillRect(startX, startY, w, h);
  }
}

canvas.addEventListener('mousedown', e => {
  drawing = true;
  startX = e.clientX; startY = e.clientY;
  curX = e.clientX; curY = e.clientY;
});

canvas.addEventListener('mousemove', e => {
  if (!drawing) return;
  curX = e.clientX; curY = e.clientY;
  redraw();
});

canvas.addEventListener('mouseup', e => {
  if (!drawing) return;
  drawing = false;
  const w = e.clientX - startX, h = e.clientY - startY;
  if (Math.abs(w) > 4 && Math.abs(h) > 4) {
    boxes.push({ x: Math.min(startX, e.clientX), y: Math.min(startY, e.clientY),
                 w: Math.abs(w), h: Math.abs(h) });
  }
  redraw();
});

document.addEventListener('keydown', async e => {
  if (e.key === 'Enter' && boxes.length > 0) {
    await invoke('submit_boxes', { boxes });
  }
  if (e.key === 'Escape') {
    await invoke('close_overlay');
  }
});
```

- [ ] **Step 4: 在 src/lib.rs 添加 Tauri commands**

在 `run()` 的 `.invoke_handler` 前添加：

```rust
#[tauri::command]
fn submit_boxes(app: tauri::AppHandle, boxes: Vec<serde_json::Value>) {
    // Task 10 中连接截图逻辑
    eprintln!("[EverComment] boxes received: {:?}", boxes);
}

#[tauri::command]
fn close_overlay(app: tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.hide();
    }
    let state = app.state::<AppState>();
    state.controller.lock().unwrap().escape();
}
```

并在 Builder 中注册：
```rust
.invoke_handler(tauri::generate_handler![submit_boxes, close_overlay])
```

- [ ] **Step 5: 编译验证**

```bash
cargo build 2>&1 | grep "^error" | head -10
```

- [ ] **Step 6: 提交**

```bash
git add ui/overlay/ src/lib.rs
git commit -m "feat: overlay canvas UI for box drawing mode"
```

---

## Task 10: Bubble UI（对话气泡）

**Files:**
- Create: `ui/bubble/index.html`
- Create: `ui/bubble/bubble.css`
- Create: `ui/bubble/bubble.js`
- Modify: `src/bubble.rs`

- [ ] **Step 1: 实现 ui/bubble/index.html**

```html
<!DOCTYPE html>
<html>
<head>
  <meta charset="UTF-8">
  <link rel="stylesheet" href="bubble.css">
</head>
<body>
  <div id="app">
    <div id="response" class="hidden"></div>
    <div id="input-row">
      <textarea id="question" placeholder="问一个问题..." rows="2" autofocus></textarea>
      <button id="send-btn">↑</button>
    </div>
    <div id="status"></div>
  </div>
  <script src="bubble.js"></script>
</body>
</html>
```

- [ ] **Step 2: 实现 ui/bubble/bubble.css**

```css
* { margin: 0; padding: 0; box-sizing: border-box; }
body {
  font: 14px/1.5 -apple-system, BlinkMacSystemFont, sans-serif;
  background: rgba(30, 30, 30, 0.88);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  color: #f0f0f0;
  border-radius: 12px;
  border: 1px solid rgba(255,255,255,0.12);
  overflow: hidden;
  width: 320px;
}
#app { display: flex; flex-direction: column; gap: 0; }
#response {
  padding: 14px 14px 0;
  max-height: 320px;
  overflow-y: auto;
  white-space: pre-wrap;
  font-size: 13px;
  line-height: 1.6;
}
#response.hidden { display: none; }
#input-row {
  display: flex; align-items: flex-end; gap: 8px;
  padding: 12px;
}
#question {
  flex: 1; resize: none;
  background: rgba(255,255,255,0.1);
  border: 1px solid rgba(255,255,255,0.2);
  border-radius: 8px;
  color: #f0f0f0;
  padding: 8px 10px;
  font: inherit;
  outline: none;
}
#send-btn {
  width: 32px; height: 32px;
  background: #4A9EFF; border: none; border-radius: 8px;
  color: #fff; font-size: 16px; cursor: pointer;
  flex-shrink: 0;
}
#send-btn:hover { background: #3a8eef; }
#status { font-size: 11px; color: rgba(255,255,255,0.4); padding: 0 14px 10px; }
```

- [ ] **Step 3: 实现 ui/bubble/bubble.js**

```javascript
const { invoke, event } = window.__TAURI__;
const responseEl = document.getElementById('response');
const questionEl = document.getElementById('question');
const sendBtn = document.getElementById('send-btn');
const statusEl = document.getElementById('status');

async function send() {
  const question = questionEl.value.trim();
  if (!question) return;

  questionEl.value = '';
  responseEl.textContent = '';
  responseEl.classList.remove('hidden');
  statusEl.textContent = '思考中...';
  sendBtn.disabled = true;

  try {
    await invoke('ask_ai', { question });
  } catch (e) {
    statusEl.textContent = '错误: ' + e;
    sendBtn.disabled = false;
  }
}

// 接收流式 token
await event.listen('ai-token', e => {
  responseEl.textContent += e.payload;
  responseEl.scrollTop = responseEl.scrollHeight;
  statusEl.textContent = '';
});

await event.listen('ai-done', () => {
  sendBtn.disabled = false;
  statusEl.textContent = '完成';
});

await event.listen('ai-error', e => {
  statusEl.textContent = '错误: ' + e.payload;
  sendBtn.disabled = false;
});

sendBtn.addEventListener('click', send);
questionEl.addEventListener('keydown', e => {
  if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); send(); }
  if (e.key === 'Escape') invoke('close_bubble');
});
```

- [ ] **Step 4: 实现 src/bubble.rs**

```rust
use anyhow::Result;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub struct BubbleContext {
    pub context_text: Option<String>,
    pub images_b64: Vec<String>,
}

pub fn open(app: &AppHandle, x: f64, y: f64, ctx: BubbleContext) -> Result<()> {
    // 屏幕边缘翻转：如果 x+340 超出屏幕则往左
    let screen_width = 1440.0_f64; // 简化；后续可用 monitor() 获取
    let win_x = if x + 340.0 > screen_width { x - 340.0 } else { x };

    if let Some(win) = app.get_webview_window("bubble") {
        win.set_position(tauri::PhysicalPosition::new(win_x, y))?;
        win.show()?;
        return Ok(());
    }

    let _win = WebviewWindowBuilder::new(app, "bubble", WebviewUrl::App("bubble/index.html".into()))
        .title("EverComment")
        .inner_size(320.0, 380.0)
        .position(win_x, y)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .resizable(false)
        .build()?;

    Ok(())
}
```

- [ ] **Step 5: 在 src/lib.rs 添加 ask_ai command**

```rust
use futures_util::StreamExt;

#[tauri::command]
async fn ask_ai(app: tauri::AppHandle, question: String) -> Result<(), String> {
    let state = app.state::<AppState>();
    let (api_key, model, backend) = {
        let cfg = state.config.lock().unwrap();
        let backend = cfg.ai.default.clone();
        let provider = cfg.providers.get(&backend).cloned()
            .ok_or("no provider config")?;
        (provider.api_key, provider.model, backend)
    };

    let req = ai::router::AiRequest {
        question,
        context_text: None,  // Task 11 中从 AppState 读取
        images_b64: vec![],
    };

    let router = ai::router::Router { backend_name: backend, api_key, model };
    let mut stream = router.stream(req).await.map_err(|e| e.to_string())?;

    while let Some(token) = stream.next().await {
        match token {
            Ok(t) => { let _ = app.emit("ai-token", t); }
            Err(e) => { let _ = app.emit("ai-error", e.to_string()); return Ok(()); }
        }
    }
    let _ = app.emit("ai-done", ());
    Ok(())
}

#[tauri::command]
fn close_bubble(app: tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("bubble") {
        let _ = win.hide();
    }
    let state = app.state::<AppState>();
    state.controller.lock().unwrap().escape();
}
```

更新 `.invoke_handler`：
```rust
.invoke_handler(tauri::generate_handler![
    submit_boxes, close_overlay, ask_ai, close_bubble
])
```

- [ ] **Step 6: 编译验证**

```bash
cargo build 2>&1 | grep "^error" | head -10
```

- [ ] **Step 7: 提交**

```bash
git add ui/bubble/ src/bubble.rs src/lib.rs
git commit -m "feat: bubble chat UI with streaming AI response"
```

---

## Task 11: 端到端集成

**Files:**
- Modify: `src/lib.rs`（热键触发完整流程）
- Modify: `src/capture/accessibility.rs`（对接 bubble context）

- [ ] **Step 1: 在 AppState 添加待发送上下文**

在 `src/lib.rs` 的 `AppState` 中：
```rust
pub struct AppState {
    pub controller: Mutex<controller::Controller>,
    pub config: Mutex<config::AppConfig>,
    pub pending_context: Mutex<Option<bubble::BubbleContext>>,
}
```

初始化：
```rust
.manage(AppState {
    controller: Mutex::new(controller::Controller::new()),
    config: Mutex::new(cfg),
    pending_context: Mutex::new(None),
})
```

- [ ] **Step 2: 热键触发时捕获文字上下文**

更新 `register_hotkey` 中的 TextMode 分支：

```rust
controller::State::TextMode => {
    // 尝试获取当前选中文字
    let app_clone = app.clone();
    tokio::spawn(async move {
        match capture::accessibility::get_selected_text() {
            Ok(sel) => {
                let state = app_clone.state::<AppState>();
                *state.pending_context.lock().unwrap() = Some(bubble::BubbleContext {
                    context_text: Some(sel.text),
                    images_b64: vec![],
                });
                let (x, y) = (sel.bounds.0 + sel.bounds.2, sel.bounds.1 + sel.bounds.3);
                let ctx = state.pending_context.lock().unwrap().take().unwrap();
                let mut ctrl = state.controller.lock().unwrap();
                ctrl.enter_bubble();
                drop(ctrl);
                let _ = bubble::open(&app_clone, x, y, ctx);
            }
            Err(e) => eprintln!("[EverComment] no text selected: {e}"),
        }
    });
}
```

- [ ] **Step 3: submit_boxes 触发截图并打开 bubble**

```rust
#[tauri::command]
async fn submit_boxes(app: tauri::AppHandle, boxes: Vec<serde_json::Value>) -> Result<(), String> {
    let mut images = vec![];
    let mut last_x = 0.0_f64;
    let mut last_y = 0.0_f64;

    for b in &boxes {
        let x = b["x"].as_f64().unwrap_or(0.0);
        let y = b["y"].as_f64().unwrap_or(0.0);
        let w = b["w"].as_f64().unwrap_or(0.0);
        let h = b["h"].as_f64().unwrap_or(0.0);
        let b64 = capture::screenshot::capture_region(x, y, w, h)
            .map_err(|e| e.to_string())?;
        images.push(b64);
        last_x = x + w;
        last_y = y + h;
    }

    // 关闭 overlay
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.hide();
    }

    let state = app.state::<AppState>();
    let mut ctrl = state.controller.lock().unwrap();
    ctrl.enter_bubble();
    drop(ctrl);

    let ctx = bubble::BubbleContext { context_text: None, images_b64: images };
    bubble::open(&app, last_x, last_y, ctx).map_err(|e| e.to_string())
}
```

- [ ] **Step 4: ask_ai 从 pending_context 读取上下文**

将 `ask_ai` 中的 `req` 构建替换为：

```rust
let ctx = {
    let state = app.state::<AppState>();
    state.pending_context.lock().unwrap().take()
};

let req = ai::router::AiRequest {
    question,
    context_text: ctx.as_ref().and_then(|c| c.context_text.clone()),
    images_b64: ctx.map(|c| c.images_b64).unwrap_or_default(),
};
```

- [ ] **Step 5: 完整手动测试**

```bash
cargo run
```

流程 A（文字）：
1. 在任意 app 选中一段文字
2. 按 `Cmd+Shift+C`
3. 气泡出现在选区旁
4. 输入问题，回车
5. AI 流式回答出现

流程 B（画框）：
1. 按 `Cmd+Shift+C`
2. 再按 `B`（待实现：在热键中添加 B 键监听切换到 BoxMode 并打开 overlay 窗口）
3. 画 1-3 个框
4. 按 Enter
5. AI 回答出现

- [ ] **Step 6: 最终提交**

```bash
git add -A
git commit -m "feat: end-to-end integration, text and box modes wired"
```

---

## Task 12: B 键切换画框模式

**Files:**
- Modify: `src/lib.rs`

- [ ] **Step 1: 在热键处理中监听 B 键（第二个快捷键）**

在 `register_hotkey` 后添加：

```rust
fn register_box_mode_hotkey(app: &AppHandle) -> anyhow::Result<()> {
    let shortcut = Shortcut::new(None, Code::KeyB);
    app.global_shortcut().on_shortcut(shortcut, |app, _shortcut, _event| {
        let state = app.state::<AppState>();
        let mut ctrl = state.controller.lock().unwrap();
        if ctrl.state() == controller::State::TextMode {
            ctrl.switch_to_box_mode();
            drop(ctrl);
            // 打开 overlay 窗口
            let app_clone = app.clone();
            let _ = open_overlay(&app_clone);
        }
    })?;
    Ok(())
}

fn open_overlay(app: &AppHandle) -> anyhow::Result<()> {
    use tauri::{WebviewUrl, WebviewWindowBuilder};
    if let Some(win) = app.get_webview_window("overlay") {
        win.show()?;
        return Ok(());
    }
    WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("overlay/index.html".into()))
        .title("")
        .fullscreen(true)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .build()?;
    Ok(())
}
```

在 `setup` 中同时注册：
```rust
.setup(|app| {
    register_hotkey(app.handle())?;
    register_box_mode_hotkey(app.handle())?;
    Ok(())
})
```

- [ ] **Step 2: 验证画框完整流程**

```bash
cargo run
```

按 `Cmd+Shift+C` → 按 `B` → 全屏变暗 → 画框 → Enter → 气泡出现。

- [ ] **Step 3: 提交**

```bash
git add src/lib.rs
git commit -m "feat: B key activates box mode overlay"
```

---

## 自检结果

**Spec 覆盖：**
- ✅ 全局热键 Cmd+Shift+C
- ✅ Comment Mode 状态机
- ✅ 文字模式：Accessibility API 提取 + 气泡定位
- ✅ 画框模式：B 键切换 + overlay UI + 多框截图 + 一次发送
- ✅ 气泡：单个，流式输出，ESC 关闭
- ✅ AI Router：Claude / OpenAI / Gemini
- ✅ 配置文件 config.toml
- ✅ 权限：Accessibility + Screen Recording（用户手动授权，首次 run 时 macOS 会弹出）

**未覆盖（超出 MVP 范围）：**
- 气泡屏幕边缘精确翻转（bubble.rs 中 hardcode 1440，后续用 monitor API 替换）
- Homebrew 分发
- 自启动 LaunchAgent
