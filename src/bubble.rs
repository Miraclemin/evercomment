use anyhow::Result;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub fn open(app: &AppHandle, x: f64, y: f64) -> Result<()> {
    if let Some(win) = app.get_webview_window("bubble") {
        let _ = win.set_position(tauri::PhysicalPosition::new(x as i32, y as i32));
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(());
    }

    WebviewWindowBuilder::new(app, "bubble", WebviewUrl::App("../ui/bubble/index.html".into()))
        .title("")
        .inner_size(380.0, 260.0)
        .position(x, y)
        .decorations(false)
        .always_on_top(true)
        .transparent(true)
        .resizable(false)
        .skip_taskbar(true)
        .build()?;

    Ok(())
}
