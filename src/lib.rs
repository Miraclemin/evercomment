pub mod ai;
pub mod bubble;
pub mod capture;
pub mod config;
pub mod controller;

use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

pub struct AppState {
    pub controller: Mutex<controller::Controller>,
    pub config: Mutex<config::AppConfig>,
}

#[tauri::command]
async fn ask_ai(app: AppHandle, question: String) {
    let (backend_name, api_key, model) = {
        let state = app.state::<AppState>();
        let cfg = state.config.lock().unwrap();
        let backend = cfg.ai.default.clone();
        let p = cfg.providers.get(&backend).cloned().unwrap_or(config::ProviderConfig {
            api_key: String::new(),
            model: "claude-opus-4-7".into(),
        });
        (backend, p.api_key, p.model)
    };

    let router = ai::router::Router { backend_name, api_key, model };
    let req = ai::router::AiRequest {
        question,
        context_text: None,
        images_b64: vec![],
    };

    match router.stream(req).await {
        Err(e) => { let _ = app.emit("ai-error", e.to_string()); }
        Ok(mut stream) => {
            use futures_util::StreamExt;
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
fn submit_boxes(app: AppHandle, boxes: Vec<serde_json::Value>) {
    eprintln!("[EverComment] boxes received: {:?}", boxes);
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.hide();
    }
    let state = app.state::<AppState>();
    state.controller.lock().unwrap().escape();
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
        })
        .invoke_handler(tauri::generate_handler![ask_ai, close_bubble, submit_boxes, close_overlay])
        .setup(|app| {
            register_hotkey(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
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
