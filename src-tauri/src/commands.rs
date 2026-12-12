use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::export;
use crate::model::{AppData, Note, Settings};
use crate::store::{push_history, reorder, Store};

pub struct AppState {
    pub data: Mutex<AppData>,
    pub store: Store,
    pub locked: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn persist(state: &AppState) -> Result<(), String> {
    let data = state.data.lock().map_err(|e| e.to_string())?;
    state.store.save(&data)
}

fn new_id() -> String {
    // 时间戳 + 计数足够区分本地便签，无需引入 uuid 依赖
    format!("{:x}-{:x}", now_ms(), std::process::id())
}

#[tauri::command]
pub fn get_data(state: State<'_, AppState>) -> Result<AppData, String> {
    Ok(state.data.lock().map_err(|e| e.to_string())?.clone())
}

#[tauri::command]
pub fn add_note(state: State<'_, AppState>, content: String, color: String) -> Result<AppData, String> {
    {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        let order = data.notes.iter().map(|n| n.order).max().map(|m| m + 1).unwrap_or(0);
        let ts = now_ms();
        data.notes.push(Note {
            id: new_id(),
            content,
            color,
            done: false,
            created_at: ts,
            updated_at: ts,
            order,
            history: Vec::new(),
        });
    }
    persist(&state)?;
    get_data(state)
}

#[tauri::command]
pub fn update_note(
    state: State<'_, AppState>,
    id: String,
    content: String,
    color: String,
) -> Result<AppData, String> {
    {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        let ts = now_ms();
        let Some(note) = data.notes.iter_mut().find(|n| n.id == id) else {
            return Err("便签不存在".into());
        };
        let (old_content, old_color) = (note.content.clone(), note.color.clone());
        push_history(note, &old_content, &content, &old_color, &color, ts);
        note.content = content;
        note.color = color;
        note.updated_at = ts;
    }
    persist(&state)?;
    get_data(state)
}

#[tauri::command]
pub fn toggle_done(state: State<'_, AppState>, id: String) -> Result<AppData, String> {
    {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        let ts = now_ms();
        let Some(note) = data.notes.iter_mut().find(|n| n.id == id) else {
            return Err("便签不存在".into());
        };
        note.done = !note.done;
        note.updated_at = ts;
    }
    persist(&state)?;
    get_data(state)
}

#[tauri::command]
pub fn delete_note(state: State<'_, AppState>, id: String) -> Result<AppData, String> {
    {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        data.notes.retain(|n| n.id != id);
    }
    persist(&state)?;
    get_data(state)
}

#[tauri::command]
pub fn move_note(state: State<'_, AppState>, id: String, target_index: usize) -> Result<AppData, String> {
    {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        reorder(&mut data.notes, &id, target_index);
    }
    persist(&state)?;
    get_data(state)
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<AppData, String> {
    {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        data.settings = settings;
    }
    persist(&state)?;
    get_data(state)
}

#[tauri::command]
pub fn set_always_on_top(window: WebviewWindow, on: bool) -> Result<bool, String> {
    window.set_always_on_top(on).map_err(|e| e.to_string())?;
    Ok(on)
}

#[tauri::command]
pub fn set_locked(
    window: WebviewWindow,
    state: State<'_, AppState>,
    locked: bool,
) -> Result<bool, String> {
    use std::sync::atomic::Ordering;
    state.locked.store(locked, Ordering::Relaxed);
    if locked {
        // 锁定后整体穿透，但顶部工具条可点，图标本身就能解回来
        crate::lock_watch::spawn_lock_watcher(window, state.locked.clone());
    } else {
        window.set_ignore_cursor_events(false).map_err(|e| e.to_string())?;
    }
    Ok(locked)
}

#[tauri::command]
pub fn hide_window(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_excel(state: State<'_, AppState>, app: AppHandle) -> Result<String, String> {
    let notes = {
        let data = state.data.lock().map_err(|e| e.to_string())?;
        data.notes.clone()
    };
    let bytes = export::to_xlsx(&notes)?;

    let dir = app.path().download_dir().or_else(|_| app.path().home_dir()).map_err(|e| e.to_string())?;
    let stamp = export::stamp_for_filename(now_ms());
    let path = dir.join(format!("sticky-note-{stamp}.xlsx"));
    std::fs::write(&path, bytes).map_err(|e| format!("写入 Excel 失败: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

