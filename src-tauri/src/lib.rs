/// 窗口所在显示器的缩放（current_monitor 在窗口未显示时可能给 1.0，这里直接问系统）
fn window_scale(win: &tauri::WebviewWindow) -> f64 {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
        if let Ok(h) = win.hwnd() {
            // SAFETY: hwnd 由 Tauri 提供且窗口存活
            let dpi = unsafe { GetDpiForWindow(h.0 as _) };
            if dpi > 0 {
                return dpi as f64 / 96.0;
            }
        }
    }
    win.scale_factor().unwrap_or(1.0)
}

mod commands;
mod lock_watch;
mod export;
mod model;
mod store;
mod tray;

use tauri::Manager;

use commands::AppState;
use store::Store;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            // 数据目录：%APPDATA%\sticky-note
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let store = Store::new(&dir);
            let first_run = !store.exists();
            let mut data = store.load();
            // 锁定是临时态：不跨会话恢复，否则重启后窗口点不到、只能靠托盘解锁
            data.settings.locked = false;

            if let Some(win) = app.get_webview_window("main") {
                // 配置里的 width/height 会按物理像素建窗，而 WebView 按显示器缩放渲染，
                // 结果是可见内容与可点击区域错位。这里用显示器 DPI 显式换算成物理像素。
                let w = data.settings.window.clone();
                let scale = window_scale(&win);
                let _ = win.set_size(tauri::PhysicalSize::new(
                    (w.width as f64 * scale).round() as u32,
                    (w.height as f64 * scale).round() as u32,
                ));
                if !first_run {
                    let _ = win.set_position(tauri::PhysicalPosition::new(
                        (w.x as f64 * scale).round() as i32,
                        (w.y as f64 * scale).round() as i32,
                    ));
                }
                let _ = win.set_always_on_top(data.settings.always_on_top);
            }

            app.manage(AppState {
                data: std::sync::Mutex::new(data),
                store,
                locked: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            });
            tray::setup(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // 窗口移动/缩放后把位置尺寸写回 settings
            let state = window.app_handle().state::<AppState>();
            match event {
                tauri::WindowEvent::Moved(pos) => {
                    let scale = window.scale_factor().unwrap_or(1.0);
                    if let Ok(mut data) = state.data.lock() {
                        data.settings.window.x = (pos.x as f64 / scale) as i32;
                        data.settings.window.y = (pos.y as f64 / scale) as i32;
                        let _ = state.store.save(&data);
                    }
                }
                tauri::WindowEvent::Resized(size) => {
                    let scale = window.scale_factor().unwrap_or(1.0);
                    if let Ok(mut data) = state.data.lock() {
                        data.settings.window.width = (size.width as f64 / scale).round() as u32;
                        data.settings.window.height = (size.height as f64 / scale).round() as u32;
                        let _ = state.store.save(&data);
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_data,
            commands::add_note,
            commands::update_note,
            commands::toggle_done,
            commands::delete_note,
            commands::move_note,
            commands::save_settings,
            commands::set_always_on_top,
            commands::set_locked,
            commands::hide_window,
            commands::export_excel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
