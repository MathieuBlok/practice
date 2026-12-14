//! Settings and score history, stored in %APPDATA%\Practice\aim\ (so the launcher can read them later).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use aim_core::{EndCondition, ModeKind, RoundResult};
use serde::{Deserialize, Serialize};

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("Practice").join("aim")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Window pixels per raw mouse count (depends on your mouse DPI, so it is adjustable).
    pub cursor_speed: f32,
    /// true = read raw mouse movement (no Windows pointer acceleration); false = normal Windows cursor.
    pub raw_input: bool,
    /// false = uncapped frame rate (default). Takes effect after a restart.
    pub vsync: bool,
    pub mode: ModeKind,
    pub end: EndCondition,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { cursor_speed: 1.0, raw_input: true, vsync: false, mode: ModeKind::Grid, end: EndCondition::Time { seconds: 60 } }
    }
}

pub fn load_settings() -> Settings {
    fs::read_to_string(data_dir().join("settings.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &Settings) {
    let dir = data_dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        if let Err(e) = fs::write(dir.join("settings.json"), json) {
            eprintln!("could not save settings: {e}");
        }
    }
}

/// One finished round per line (JSON Lines).
pub fn append_result(result: &RoundResult) {
    let dir = data_dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let Ok(mut value) = serde_json::to_value(result) else { return };
    if let Some(map) = value.as_object_mut() {
        let played_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        map.insert("played_at".to_owned(), serde_json::Value::from(played_at));
    }
    let json = value.to_string();
    match OpenOptions::new().create(true).append(true).open(dir.join("history.jsonl")) {
        Ok(mut file) => {
            if let Err(e) = writeln!(file, "{json}") {
                eprintln!("could not save result: {e}");
            }
        }
        Err(e) => eprintln!("could not open history file: {e}"),
    }
}

/// Highest score so far for this mode and end condition.
pub fn best_score(mode: ModeKind, end: EndCondition) -> Option<u32> {
    let text = fs::read_to_string(data_dir().join("history.jsonl")).ok()?;
    text.lines()
        .filter_map(|line| serde_json::from_str::<RoundResult>(line).ok())
        .filter(|r| r.mode == mode && r.end == end)
        .map(|r| r.score)
        .max()
}
