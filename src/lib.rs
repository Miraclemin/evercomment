pub mod ai;
pub mod bubble;
pub mod capture;
pub mod config;
pub mod controller;

use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

pub struct PendingContext {
    pub context_text: Option<String>,
    pub images_b64: Vec<String>,
    pub bubble_x: f64,
    pub bubble_y: f64,
}

impl Default for PendingContext {
    fn default() -> Self {
        Self { context_text: None, images_b64: vec![], bubble_x: 720.0, bubble_y: 400.0 }
    }
}

pub struct AppState {
    pub controller: Mutex<controller::Controller>,
    pub config: Mutex<config::AppConfig>,
    pub pending: Mutex<PendingContext>,
}

#[tauri::command]
async fn ask_ai(app: AppHandle, question: String) {
    let (backend_name, api_key, model, context_text, images_b64) = {
        let state = app.state::<AppState>();
        let cfg = state.config.lock().unwrap();
        let backend = cfg.ai.default.clone();
        let p = cfg.providers.get(&backend).cloned().unwrap_or(config::ProviderConfig {
            api_key: String::new(),
            model: "claude-opus-4-7".into(),
        });
        let pending = state.pending.lock().unwrap();
        (backend, p.api_key, p.model, pending.context_text.clone(), pending.images_b64.clone())
    };

    let router = ai::router::Router { backend_name, api_key, model };
    let req = ai::router::AiRequest { question, context_text, images_b64 };

    match router.stream(req).await {
        Err(e) => { let _ = app.emit("ai-error", e.to_string()); }
        Ok(stream) => {
            use futures_util::StreamExt;
            let mut stream = stream;
            while let Some(result) = stream.next().await {
                match result {
                    Ok(token) => { let _ = app.emit("ai-token", token); }
                    Err(e) => { let _ = app.emit("ai-error", e.to_string()); break; }
                }
            }
            let _ = app.emit("ai-done", ());
        }
    }
}

#[tauri::command]
fn close_bubble(app: AppHandle) {
    if let Some(win) = app.get_webview_window("bubble") {
        let _ = win.hide();
    }
    let state = app.state::<AppState>();
    state.controller.lock().unwrap().escape();
}

#[tauri::command]
async fn submit_boxes(app: AppHandle, boxes: Vec<serde_json::Value>) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.hide();
    }

    let mut images = vec![];
    let mut bubble_x = 720.0_f64;
    let mut bubble_y = 400.0_f64;

    for (i, b) in boxes.iter().enumerate() {
        let x = b["x"].as_f64().unwrap_or(0.0);
        let y = b["y"].as_f64().unwrap_or(0.0);
        let w = b["w"].as_f64().unwrap_or(100.0);
        let h = b["h"].as_f64().unwrap_or(100.0);
        if i == 0 {
            bubble_x = (x + w).min(1200.0);
            bubble_y = y;
        }
        match capture::screenshot::capture_region(x, y, w, h) {
            Ok(b64) => images.push(b64),
            Err(e) => eprintln!("[EverComment] screenshot error: {e}"),
        }
    }

    {
        let state = app.state::<AppState>();
        let mut pending = state.pending.lock().unwrap();
        pending.context_text = None;
        pending.images_b64 = images;
        pending.bubble_x = bubble_x;
        pending.bubble_y = bubble_y;
    }

    {
        let state = app.state::<AppState>();
        state.controller.lock().unwrap().enter_bubble();
    }

    let _ = bubble::open(&app, bubble_x, bubble_y);
}

#[tauri::command]
fn close_overlay(app: AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.hide();
    }
    let state = app.state::<AppState>();
    state.controller.lock().unwrap().escape();
}

pub fn run() {
    let cfg = config::load().unwrap_or_default();

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState {
            controller: Mutex::new(controller::Controller::new()),
            config: Mutex::new(cfg),
            pending: Mutex::new(PendingContext::default()),
        })
        .invoke_handler(tauri::generate_handler![ask_ai, close_bubble, submit_boxes, close_overlay])
        .setup(|app| {
            register_hotkey(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn open_overlay(app: &AppHandle) -> anyhow::Result<()> {
    use tauri::{WebviewUrl, WebviewWindowBuilder};

    if let Some(win) = app.get_webview_window("overlay") {
        win.show()?;
        win.set_focus()?;
        return Ok(());
    }

    WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("../ui/overlay/index.html".into()))
        .title("")
        .fullscreen(true)
        .decorations(false)
        .always_on_top(true)
        .transparent(true)
        .skip_taskbar(true)
        .build()?;

    Ok(())
}

fn register_hotkey(app: &AppHandle) -> anyhow::Result<()> {
    let shortcut = Shortcut::new(Some(Modifiers::META | Modifiers::SHIFT), Code::KeyC);
    app.global_shortcut()
        .on_shortcut(shortcut, |app, _shortcut, _event| {
            let state = app.state::<AppState>();
            let mut ctrl = state.controller.lock().unwrap();
            ctrl.toggle();
            let new_state = ctrl.state();
            drop(ctrl);

            match new_state {
                controller::State::TextMode => {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let (text, x, y) = match capture::accessibility::get_selected_text() {
                            Ok(s) => (Some(s.text), s.anchor.0, s.anchor.1),
                            Err(e) => {
                                eprintln!("[EverComment] text capture failed: {e}");
                                (None, 720.0, 400.0)
                            }
                        };
                        {
                            let state = app.state::<AppState>();
                            let mut pending = state.pending.lock().unwrap();
                            pending.context_text = text;
                            pending.images_b64.clear();
                            pending.bubble_x = x;
                            pending.bubble_y = y;
                        }
                        {
                            let state = app.state::<AppState>();
                            state.controller.lock().unwrap().enter_bubble();
                        }
                        let _ = bubble::open(&app, x, y + 20.0);
                    });
                }
                controller::State::Idle => {
                    if let Some(win) = app.get_webview_window("bubble") {
                        let _ = win.hide();
                    }
                    if let Some(win) = app.get_webview_window("overlay") {
                        let _ = win.hide();
                    }
                }
                _ => {}
            }
        })?;

    let b_shortcut = Shortcut::new(None, Code::KeyB);
    app.global_shortcut()
        .on_shortcut(b_shortcut, |app, _shortcut, _event| {
            let state = app.state::<AppState>();
            let mut ctrl = state.controller.lock().unwrap();
            if ctrl.state() == controller::State::TextMode {
                ctrl.switch_to_box_mode();
                drop(ctrl);
                let _ = open_overlay(app);
            }
        })?;

    Ok(())
}
