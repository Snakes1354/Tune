//! Saves and loads Petal's JSON files (settings, saved lists, last session)
//! in the app's config folder. The frontend owns the shape of each file.

use std::fs;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};

/// Only these names may be read or written, so the frontend can never
/// touch any other file through these commands.
const ALLOWED: [&str; 3] = ["settings", "data", "session"];

fn file_path(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    if !ALLOWED.contains(&name) {
        return Err(format!("unknown store: {name}"));
    }
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{name}.json")))
}

/// Returns the stored JSON, or `null` when nothing has been saved yet
/// (or the file is unreadable, so a damaged file never stops the app opening).
#[tauri::command]
pub fn load_json(app: AppHandle, name: String) -> Result<serde_json::Value, String> {
    let path = file_path(&app, &name)?;
    match fs::read_to_string(&path) {
        Ok(text) => Ok(serde_json::from_str(&text).unwrap_or(serde_json::Value::Null)),
        Err(_) => Ok(serde_json::Value::Null),
    }
}

/// Writes to a temporary file first and then renames it, so a crash or
/// power cut mid-save cannot leave a half-written file behind.
#[tauri::command]
pub fn save_json(app: AppHandle, name: String, value: serde_json::Value) -> Result<(), String> {
    let path = file_path(&app, &name)?;
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}
