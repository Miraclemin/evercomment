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
        .invoke_handler(tauri::generate_handler![submit_boxes, close_overlay])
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
