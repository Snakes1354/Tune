//! Spotify sign-in, and starting or hiding the official Spotify app.
//!
//! Sign-in uses Spotify's "authorization code with PKCE" flow, which needs
//! only the user's Client ID (no secret). The sign-in pass (refresh token)
//! is kept in the app's config folder on this PC and never leaves it.
//! Playback itself goes through the official Spotify desktop app, which
//! Petal controls with Spotify's Web API from the frontend.

use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

/// Must match the Redirect URI the user enters in their Spotify app settings.
pub const REDIRECT_PORT: u16 = 8898;
pub const REDIRECT_URI: &str = "http://127.0.0.1:8898/callback";

const SCOPES: &str = "user-read-private playlist-read-private playlist-read-collaborative \
playlist-modify-private playlist-modify-public user-library-read user-library-modify \
user-read-recently-played user-top-read user-read-playback-state user-modify-playback-state \
user-read-currently-playing";

/// How long to wait for the user to finish signing in in their browser.
const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Serialize, Deserialize, Clone)]
struct Tokens {
    client_id: String,
    access_token: String,
    refresh_token: String,
    /// Seconds since 1970 when the access token stops working.
    expires_at: u64,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: u64,
}

/// Only one token refresh at a time.
pub struct SpotifyState {
    lock: Mutex<()>,
}

impl SpotifyState {
    pub fn new() -> Self {
        Self { lock: Mutex::new(()) }
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn tokens_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("spotify-sign-in.json"))
}

fn load_tokens(app: &AppHandle) -> Option<Tokens> {
    let text = std::fs::read_to_string(tokens_path(app).ok()?).ok()?;
    serde_json::from_str(&text).ok()
}

fn save_tokens(app: &AppHandle, tokens: &Tokens) -> Result<(), String> {
    let path = tokens_path(app)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string(tokens).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

fn random_text(bytes: usize) -> Result<String, String> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).map_err(|e| e.to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

fn query_value(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then(|| percent_encoding::percent_decode_str(v).decode_utf8_lossy().into_owned())
    })
}

async fn request_tokens(form: &[(&str, &str)]) -> Result<TokenResponse, String> {
    let resp = reqwest::Client::new()
        .post("https://accounts.spotify.com/api/token")
        .form(form)
        .send()
        .await
        .map_err(|e| format!("Couldn't reach Spotify: {e}"))?;
    let status = resp.status();
    let body = resp.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("Spotify refused the sign-in ({status}): {body}"));
    }
    serde_json::from_str(&body).map_err(|e| format!("Unexpected answer from Spotify: {e}"))
}

const PAGE_OK: &str = "<!doctype html><meta charset=utf-8><title>Petal</title>\
<body style=\"font-family:Segoe UI,sans-serif;background:#12131a;color:#f2f3f7;display:flex;\
align-items:center;justify-content:center;height:100vh;margin:0\"><div style=\"text-align:center\">\
<h1>You're signed in to Spotify</h1><p>You can close this tab and go back to Petal.</p></div>";

const PAGE_FAIL: &str = "<!doctype html><meta charset=utf-8><title>Petal</title>\
<body style=\"font-family:Segoe UI,sans-serif;background:#12131a;color:#f2f3f7;display:flex;\
align-items:center;justify-content:center;height:100vh;margin:0\"><div style=\"text-align:center\">\
<h1>Sign-in didn't finish</h1><p>Go back to Petal and try again.</p></div>";

/// Waits for the browser to come back to the Redirect URI, answers it with a
/// small page, and returns the query string Spotify sent.
async fn wait_for_redirect(listener: TcpListener) -> Result<String, String> {
    loop {
        let (mut stream, _) = listener.accept().await.map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; 8192];
        let n = stream.read(&mut buf).await.unwrap_or(0);
        let request = String::from_utf8_lossy(&buf[..n]);
        let target = request.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("");
        // Browsers also ask for /favicon.ico and the like; ignore those.
        let Some(query) = target.strip_prefix("/callback?") else {
            let _ = stream
                .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .await;
            continue;
        };
        let ok = query_value(query, "code").is_some();
        let page = if ok { PAGE_OK } else { PAGE_FAIL };
        let reply = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            page.len(),
            page
        );
        let _ = stream.write_all(reply.as_bytes()).await;
        let _ = stream.flush().await;
        return Ok(query.to_string());
    }
}

/// Opens Spotify's sign-in page in the browser and waits for the user to agree.
#[tauri::command]
pub async fn spotify_sign_in(app: AppHandle, client_id: String) -> Result<(), String> {
    let client_id = client_id.trim().to_string();
    if client_id.len() < 16 || !client_id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("That doesn't look like a Client ID. It's a long mix of letters and numbers.".into());
    }
    let listener = TcpListener::bind(("127.0.0.1", REDIRECT_PORT)).await.map_err(|_| {
        format!("Port {REDIRECT_PORT} is busy. Close any other Petal window or sign-in tab and try again.")
    })?;

    let verifier = random_text(64)?;
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = random_text(16)?;
    let enc = |s: &str| percent_encoding::utf8_percent_encode(s, percent_encoding::NON_ALPHANUMERIC).to_string();
    let url = format!(
        "https://accounts.spotify.com/authorize?response_type=code&client_id={}&scope={}&redirect_uri={}&state={}&code_challenge_method=S256&code_challenge={}",
        enc(&client_id),
        enc(SCOPES),
        enc(REDIRECT_URI),
        enc(&state),
        enc(&challenge)
    );
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())?;

    let query = tokio::time::timeout(SIGN_IN_TIMEOUT, wait_for_redirect(listener))
        .await
        .map_err(|_| "Sign-in timed out. Try again.".to_string())??;

    if query_value(&query, "state").as_deref() != Some(state.as_str()) {
        return Err("Sign-in answer didn't match. Try again.".into());
    }
    if let Some(err) = query_value(&query, "error") {
        return Err(if err == "access_denied" {
            "You chose not to allow Petal. Nothing was changed.".into()
        } else {
            format!("Spotify said: {err}")
        });
    }
    let code = query_value(&query, "code").ok_or("Spotify didn't send a sign-in code.")?;

    let t = request_tokens(&[
        ("grant_type", "authorization_code"),
        ("code", &code),
        ("redirect_uri", REDIRECT_URI),
        ("client_id", &client_id),
        ("code_verifier", &verifier),
    ])
    .await?;
    let refresh_token = t.refresh_token.ok_or("Spotify didn't send a sign-in pass.")?;
    save_tokens(
        &app,
        &Tokens {
            client_id,
            access_token: t.access_token,
            refresh_token,
            expires_at: now() + t.expires_in,
        },
    )
}

/// A working access token, renewed when it's about to run out.
/// `None` means Petal isn't signed in to Spotify.
#[tauri::command]
pub async fn spotify_token(
    app: AppHandle,
    state: tauri::State<'_, SpotifyState>,
    force_refresh: Option<bool>,
) -> Result<Option<String>, String> {
    let _guard = state.lock.lock().await;
    let Some(mut tokens) = load_tokens(&app) else { return Ok(None) };
    if !force_refresh.unwrap_or(false) && tokens.expires_at > now() + 60 {
        return Ok(Some(tokens.access_token));
    }
    let t = request_tokens(&[
        ("grant_type", "refresh_token"),
        ("refresh_token", &tokens.refresh_token),
        ("client_id", &tokens.client_id),
    ])
    .await;
    match t {
        Ok(t) => {
            tokens.access_token = t.access_token;
            if let Some(r) = t.refresh_token {
                tokens.refresh_token = r;
            }
            tokens.expires_at = now() + t.expires_in;
            save_tokens(&app, &tokens)?;
            Ok(Some(tokens.access_token))
        }
        // A refused refresh means the sign-in was withdrawn: sign out cleanly.
        Err(e) if e.starts_with("Spotify refused") => {
            let _ = std::fs::remove_file(tokens_path(&app)?);
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

#[tauri::command]
pub fn spotify_sign_out(app: AppHandle) -> Result<(), String> {
    let path = tokens_path(&app)?;
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The name Spotify gives this PC in its device list.
#[tauri::command]
pub fn computer_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_default()
}

/// Starts the official Spotify app (or brings it forward if it's running).
#[tauri::command]
pub fn start_spotify_app(app: AppHandle) -> Result<(), String> {
    app.opener()
        .open_url("spotify:", None::<&str>)
        .map_err(|_| "Couldn't start the Spotify app. Is it installed?".to_string())
}

/// Hides (or shows) the Spotify app's windows. It keeps playing while hidden.
/// Returns how many windows were changed.
#[tauri::command]
pub fn set_spotify_app_hidden(hidden: bool) -> u32 {
    platform::set_spotify_windows_hidden(hidden)
}

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindow, GetWindowTextLengthW, GetWindowThreadProcessId, GW_OWNER,
        IsWindowVisible, SW_HIDE, SW_SHOW, ShowWindow,
    };

    struct Search {
        hidden: bool,
        changed: u32,
    }

    fn is_spotify_process(pid: u32) -> bool {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return false;
            }
            let mut buf = [0u16; 512];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len) != 0;
            CloseHandle(handle);
            ok && String::from_utf16_lossy(&buf[..len as usize])
                .to_ascii_lowercase()
                .ends_with("\\spotify.exe")
        }
    }

    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        unsafe {
            let search = &mut *(data as *mut Search);
            // Only the app's main windows: titled, top-level, not owned by another window.
            if GetWindowTextLengthW(hwnd) == 0 || !GetWindow(hwnd, GW_OWNER).is_null() {
                return 1;
            }
            let visible = IsWindowVisible(hwnd) != 0;
            if visible != search.hidden {
                return 1;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if is_spotify_process(pid) {
                ShowWindow(hwnd, if search.hidden { SW_HIDE } else { SW_SHOW });
                search.changed += 1;
            }
            1
        }
    }

    pub fn set_spotify_windows_hidden(hidden: bool) -> u32 {
        let mut search = Search { hidden, changed: 0 };
        unsafe {
            EnumWindows(Some(visit), &mut search as *mut Search as LPARAM);
        }
        search.changed
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn set_spotify_windows_hidden(_hidden: bool) -> u32 {
        0
    }
}
