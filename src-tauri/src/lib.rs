mod commands;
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
            let data = store.load();

            // 恢复窗口位置/尺寸与置顶状态
            if let Some(win) = app.get_webview_window("main") {
                let w = &data.settings.window;
                let _ = win.set_size(tauri::PhysicalSize::new(w.width, w.height));
                let _ = win.set_position(tauri::PhysicalPosition::new(w.x, w.y));
                let _ = win.set_always_on_top(data.settings.always_on_top);
            }

            app.manage(AppState { data: std::sync::Mutex::new(data), store });
            tray::setup(app.handle())?;
            Ok(())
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
