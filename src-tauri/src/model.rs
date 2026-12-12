use serde::{Deserialize, Serialize};

pub const DATA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub at: u64,
    pub old_content: String,
    pub new_content: String,
    pub old_color: String,
    pub new_color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub content: String,
    pub color: String,
    pub done: bool,
    pub created_at: u64,
    pub updated_at: u64,
    pub order: i64,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WindowState {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Default for WindowState {
    fn default() -> Self {
        Self { x: 100, y: 100, width: 320, height: 400 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub paper_color: String,
    pub text_color: String,
    pub ui_color: String,
    pub opacity: f32,
    pub max_lines: u32,
    pub background_image: Option<String>,
    pub background_color: Option<String>,
    pub always_on_top: bool,
    pub locked: bool,
    pub auto_launch: bool,
    pub window: WindowState,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            paper_color: "#2d2d2d".into(),
            text_color: "#ffffff".into(),
            ui_color: "#ffffff".into(),
            opacity: 1.0,
            max_lines: 3,
            background_image: None,
            background_color: None,
            always_on_top: false,
            locked: false,
            auto_launch: false,
            window: WindowState::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppData {
    pub version: u32,
    pub notes: Vec<Note>,
    pub settings: Settings,
}

impl Default for AppData {
    fn default() -> Self {
        Self { version: DATA_VERSION, notes: Vec::new(), settings: Settings::default() }
    }
}
