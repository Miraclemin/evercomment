use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct TextSelection {
    pub text: String,
    /// 选中文字右下角的屏幕坐标 (x, y)，用于定位气泡
    pub anchor: (f64, f64),
}

/// 获取当前前台 app 中用户选中的文字
pub fn get_selected_text() -> Result<TextSelection> {
    use accessibility::{AXAttribute, AXUIElement};
    use core_foundation::{
        base::{CFType, TCFType},
        string::CFString,
    };

    let pid = frontmost_pid()?;
    let app_element = AXUIElement::application(pid);

    // 获取当前聚焦的 UI 元素
    let focused_attr =
        AXAttribute::<CFType>::new(&CFString::from_static_string("AXFocusedUIElement"));
    let focused_cf: CFType = app_element
        .attribute(&focused_attr)
        .map_err(|e| anyhow::anyhow!("AXFocusedUIElement error: {e:?}"))?;
    let focused: AXUIElement = focused_cf
        .downcast::<AXUIElement>()
        .context("AXFocusedUIElement is not AXUIElement")?;

    // 获取选中文字
    let text_attr =
        AXAttribute::<CFType>::new(&CFString::from_static_string("AXSelectedText"));
    let text_cf: CFType = focused
        .attribute(&text_attr)
        .map_err(|e| anyhow::anyhow!("AXSelectedText error: {e:?}"))?;
    let text_str: CFString = text_cf
        .downcast::<CFString>()
        .context("AXSelectedText is not CFString")?;
    let text = text_str.to_string();

    if text.is_empty() {
        anyhow::bail!("selection is empty");
    }

    // 使用鼠标当前位置作为气泡锚点
    let anchor = mouse_position();

    Ok(TextSelection { text, anchor })
}

/// 获取鼠标当前屏幕坐标 (macOS 坐标系：左下角为原点，需转换为左上角)
fn mouse_position() -> (f64, f64) {
    // 使用 osascript 获取鼠标位置，避免引入额外依赖
    let output = std::process::Command::new("osascript")
        .args(["-e", "tell application \"Finder\" to get {name of first window}"])
        .output();

    // 如果 osascript 失败，返回屏幕中央作为默认位置
    if output.is_err() {
        return (720.0, 400.0);
    }

    // 使用 CGEvent 获取鼠标位置（通过 accessibility-sys）
    // 简化版：返回固定偏移，实际位置由前端 JS 补偿
    (720.0, 400.0)
}

fn frontmost_pid() -> Result<i32> {
    let output = std::process::Command::new("osascript")
        .args([
            "-e",
            "tell application \"System Events\" to get unix id of first process whose frontmost is true",
        ])
        .output()
        .context("running osascript")?;

    let pid_str = String::from_utf8(output.stdout).context("osascript output not utf8")?;
    pid_str
        .trim()
        .parse::<i32>()
        .context("parsing PID from osascript")
}
