//! Reads the Music Folder: finds Local Files, reads their song details,
//! and finds their Cover Art (inside the file, else a Folder Cover).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use lofty::file::{AudioFile, TaggedFileExt};
use lofty::tag::Accessor;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use walkdir::WalkDir;

/// File types Petal plays. The webview decodes all of them natively.
pub const AUDIO_EXTENSIONS: [&str; 6] = ["mp3", "flac", "m4a", "wav", "ogg", "opus"];

/// Picture files used as a Folder Cover, in order of preference.
const FOLDER_COVER_NAMES: [&str; 5] = ["cover", "folder", "front", "album", "albumart"];
const PICTURE_EXTENSIONS: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LocalFile {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub track_number: Option<u32>,
    pub duration_secs: f64,
    pub format: String,
    /// Modification time, used to skip re-reading unchanged files.
    pub modified: u64,
}

pub fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn modified_secs(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Reads one file's details. A file with no details falls back to its
/// file name as the title, so it still shows up and plays.
fn read_file(path: &Path) -> LocalFile {
    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string();
    let format = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_uppercase();

    let mut file = LocalFile {
        path: path.to_string_lossy().into_owned(),
        title: fallback_title,
        artist: "Unknown artist".into(),
        album: "Unknown album".into(),
        track_number: None,
        duration_secs: 0.0,
        format,
        modified: modified_secs(path),
    };

    if let Ok(tagged) = lofty::read_from_path(path) {
        file.duration_secs = tagged.properties().duration().as_secs_f64();
        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
            if let Some(t) = tag.title().filter(|s| !s.trim().is_empty()) {
                file.title = t.into_owned();
            }
            if let Some(a) = tag.artist().filter(|s| !s.trim().is_empty()) {
                file.artist = a.into_owned();
            }
            if let Some(a) = tag.album().filter(|s| !s.trim().is_empty()) {
                file.album = a.into_owned();
            }
            file.track_number = tag.track();
        }
    }
    file
}

fn cache_path(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_cache_dir().ok()?;
    fs::create_dir_all(&dir).ok()?;
    Some(dir.join("library.json"))
}

/// Lists every Local File in the Music Folder. Files whose modification
/// time hasn't changed since the last scan come from the cache, so
/// re-opening the app doesn't re-read thousands of files.
#[tauri::command]
pub async fn scan_music_folder(app: AppHandle, folder: String) -> Result<Vec<LocalFile>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = PathBuf::from(&folder);
        if !root.is_dir() {
            return Err(format!("Music Folder not found: {folder}"));
        }
        // Let the webview play files from this folder, and nothing else.
        app.asset_protocol_scope()
            .allow_directory(&root, true)
            .map_err(|e| e.to_string())?;

        let cache_file = cache_path(&app);
        let cached: HashMap<String, LocalFile> = cache_file
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str::<Vec<LocalFile>>(&t).ok())
            .map(|v| v.into_iter().map(|f| (f.path.clone(), f)).collect())
            .unwrap_or_default();

        let mut files = Vec::new();
        for entry in WalkDir::new(&root).follow_links(true).into_iter().flatten() {
            let path = entry.path();
            if !entry.file_type().is_file() || !is_audio(path) {
                continue;
            }
            let key = path.to_string_lossy().into_owned();
            let modified = modified_secs(path);
            match cached.get(&key) {
                Some(hit) if hit.modified == modified => files.push(hit.clone()),
                _ => files.push(read_file(path)),
            }
        }

        if let Some(p) = cache_file {
            if let Ok(text) = serde_json::to_string(&files) {
                let _ = fs::write(p, text);
            }
        }
        Ok(files)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Lets the webview show one picture the user chose (the background picture).
#[tauri::command]
pub fn allow_picture(app: AppHandle, path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    let ok = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| PICTURE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false);
    if !ok || !p.is_file() {
        return Err("Not a picture file".into());
    }
    app.asset_protocol_scope()
        .allow_file(&p)
        .map_err(|e| e.to_string())
}

fn mime_for(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else {
        "image/jpeg"
    }
}

fn folder_cover(audio: &Path) -> Option<Vec<u8>> {
    let dir = audio.parent()?;
    let mut found: Vec<(usize, PathBuf)> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let stem = p.file_stem()?.to_str()?.to_ascii_lowercase();
            let ext = p.extension()?.to_str()?.to_ascii_lowercase();
            if !PICTURE_EXTENSIONS.contains(&ext.as_str()) {
                return None;
            }
            let rank = FOLDER_COVER_NAMES.iter().position(|n| *n == stem)?;
            Some((rank, p))
        })
        .collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().find_map(|(_, p)| fs::read(p).ok())
}

/// Cover Art for a Local File: the picture inside the file first,
/// then a Folder Cover. `None` means the frontend shows the Placeholder Tile.
pub fn cover_art(audio: &Path) -> Option<(Vec<u8>, &'static str)> {
    if !is_audio(audio) || !audio.is_file() {
        return None;
    }
    let embedded = lofty::read_from_path(audio).ok().and_then(|tagged| {
        let tag = tagged.primary_tag().or_else(|| tagged.first_tag())?;
        tag.pictures().first().map(|p| p.data().to_vec())
    });
    let bytes = embedded.or_else(|| folder_cover(audio))?;
    let mime = mime_for(&bytes);
    Some((bytes, mime))
}
