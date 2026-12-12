use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::WebviewWindow;

/// 锁定时窗口整体鼠标穿透，但顶部工具条仍然可点——
/// 否则点了锁定就再也点不到图标，只能去托盘解锁。
/// 做法：轮询全局光标位置，光标落在工具条区域内时临时取消穿透。
const TOOLBAR_LOGICAL_HEIGHT: f64 = 40.0;

pub fn spawn_lock_watcher(win: WebviewWindow, locked: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut ignoring = true;
        let _ = win.set_ignore_cursor_events(true);
        while locked.load(Ordering::Relaxed) {
            if let Some(over_toolbar) = cursor_over_toolbar(&win) {
                let want_ignore = !over_toolbar;
                if want_ignore != ignoring {
                    let _ = win.set_ignore_cursor_events(want_ignore);
                    ignoring = want_ignore;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
        let _ = win.set_ignore_cursor_events(false);
    });
}

#[cfg(windows)]
fn cursor_over_toolbar(win: &WebviewWindow) -> Option<bool> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

    let mut p = POINT { x: 0, y: 0 };
    // SAFETY: GetCursorPos 只写入调用方提供的 POINT
    if unsafe { GetCursorPos(&mut p) } == 0 {
        return None;
    }
    let pos = win.outer_position().ok()?;
    let size = win.outer_size().ok()?;
    let scale = win.scale_factor().ok()?;
    let (cx, cy) = (p.x, p.y);
    let inside_x = cx >= pos.x && cx <= pos.x + size.width as i32;
    let inside_y = cy >= pos.y && cy <= pos.y + size.height as i32;
    if !inside_x || !inside_y {
        return Some(false);
    }
    let toolbar_bottom = pos.y + (TOOLBAR_LOGICAL_HEIGHT * scale) as i32;
    Some(cy <= toolbar_bottom)
}

#[cfg(not(windows))]
fn cursor_over_toolbar(_win: &WebviewWindow) -> Option<bool> {
    None
}
