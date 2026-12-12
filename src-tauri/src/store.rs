use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::model::{AppData, HistoryEntry, Note};

/// 数据文件读写：临时文件 + 原子重命名，避免写一半崩溃丢数据。
pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(dir: &Path) -> Self {
        Self { path: dir.join("data.json") }
    }

    /// 数据文件是否已存在（用于区分首次启动）
    pub fn exists(&self) -> bool {
        self.path.exists()
    }

    pub fn load(&self) -> AppData {
        let raw = match fs::read_to_string(&self.path) {
            Ok(s) => s,
            Err(_) => return AppData::default(),
        };
        serde_json::from_str(&raw).unwrap_or_else(|e| {
            eprintln!("data.json 解析失败，使用空数据: {e}");
            AppData::default()
        })
    }

    pub fn save(&self, data: &AppData) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建数据目录失败: {e}"))?;
        }
        let json = serde_json::to_string_pretty(data).map_err(|e| format!("序列化失败: {e}"))?;
        let tmp = self.path.with_extension("json.tmp");
        {
            let mut f = fs::File::create(&tmp).map_err(|e| format!("创建临时文件失败: {e}"))?;
            f.write_all(json.as_bytes()).map_err(|e| format!("写入失败: {e}"))?;
            f.sync_all().map_err(|e| format!("刷盘失败: {e}"))?;
        }
        fs::rename(&tmp, &self.path).map_err(|e| format!("替换数据文件失败: {e}"))
    }
}

/// 追加一条修改历史（内容或颜色有变化时才记录）。
pub fn push_history(note: &mut Note, old_content: &str, new_content: &str, old_color: &str, new_color: &str, at: u64) {
    if old_content == new_content && old_color == new_color {
        return;
    }
    note.history.push(HistoryEntry {
        at,
        old_content: old_content.to_string(),
        new_content: new_content.to_string(),
        old_color: old_color.to_string(),
        new_color: new_color.to_string(),
    });
}

/// 把某个便签移动到目标位置，重排 order 并返回是否发生变化。
pub fn reorder(notes: &mut [Note], id: &str, target_index: usize) -> bool {
    let Some(from) = notes.iter().position(|n| n.id == id) else { return false };
    let to = target_index.min(notes.len().saturating_sub(1));
    if from == to {
        return false;
    }
    let mut sorted: Vec<Note> = notes.to_vec();
    sorted.sort_by_key(|n| n.order);
    let moved = sorted.remove(from);
    sorted.insert(to, moved);
    for (i, n) in sorted.iter_mut().enumerate() {
        n.order = i as i64;
    }
    notes.clone_from_slice(&sorted);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Note, Settings, DATA_VERSION};

    fn note(id: &str, order: i64) -> Note {
        Note {
            id: id.into(),
            content: format!("note {id}"),
            color: "#ffffff".into(),
            done: false,
            created_at: 1,
            updated_at: 1,
            order,
            history: Vec::new(),
        }
    }

    #[test]
    fn history_only_when_changed() {
        let mut n = note("a", 0);
        push_history(&mut n, "x", "x", "#fff", "#fff", 10);
        assert!(n.history.is_empty(), "无变化不记录历史");
        push_history(&mut n, "x", "y", "#fff", "#fff", 11);
        assert_eq!(n.history.len(), 1);
        assert_eq!(n.history[0].old_content, "x");
        assert_eq!(n.history[0].new_content, "y");
    }

    #[test]
    fn reorder_moves_and_renumbers() {
        let mut notes = vec![note("a", 0), note("b", 1), note("c", 2)];
        assert!(reorder(&mut notes, "c", 0));
        let ids: Vec<&str> = notes.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, vec!["c", "a", "b"]);
        let orders: Vec<i64> = notes.iter().map(|n| n.order).collect();
        assert_eq!(orders, vec![0, 1, 2], "order 连续重排");
        assert!(!reorder(&mut notes, "c", 0), "位置不变返回 false");
    }

    #[test]
    fn save_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("sn-store-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = Store::new(&dir);
        let mut data = AppData::default();
        data.notes.push(note("x", 0));
        data.settings.max_lines = 5;
        store.save(&data).expect("save ok");
        let back = store.load();
        assert_eq!(back.version, DATA_VERSION);
        assert_eq!(back.notes.len(), 1);
        assert_eq!(back.notes[0].content, "note x");
        assert_eq!(back.settings.max_lines, 5);
        assert_eq!(back.settings.paper_color, Settings::default().paper_color);
        let _ = fs::remove_dir_all(&dir);
    }
}
