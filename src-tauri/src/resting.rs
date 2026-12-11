//! Resting: while a full-screen program (usually a game), or one of the
//! user's listed games, is in front, Petal hides its window so it stops
//! drawing, and keeps the music playing. When the program closes, Petal
//! comes back if it was showing before.
//!
//! Whenever Petal's window is hidden (Resting, in the tray or minimized), the web view
//! is also asked to use as little memory as it can, leaving more for games.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

/// How often to check. Each check is a couple of cheap system calls.
const CHECK_EVERY: Duration = Duration::from_secs(2);

pub struct RestingState {
    pub enabled: AtomicBool,
    /// Program file names (lowercase, like "game.exe") that start Resting
    /// even when they play in a window.
    pub games: Mutex<Vec<String>>,
}

#[tauri::command]
pub fn set_auto_rest(state: tauri::State<'_, Arc<RestingState>>, enabled: bool) {
    state.enabled.store(enabled, Ordering::Relaxed);
}

#[tauri::command]
pub fn set_rest_games(state: tauri::State<'_, Arc<RestingState>>, games: Vec<String>) {
    let clean = games
        .into_iter()
        .map(|g| g.trim().to_lowercase())
        .filter(|g| !g.is_empty() && g.len() < 260)
        .take(100)
        .collect();
    if let Ok(mut list) = state.games.lock() {
        *list = clean;
    }
}

pub fn start(app: AppHandle, state: Arc<RestingState>) {
    std::thread::spawn(move || {
        let mut resting = false;
        let mut was_visible = false;
        let mut low_memory = false;
        loop {
            std::thread::sleep(CHECK_EVERY);
            let Some(window) = app.get_webview_window("main") else { continue };
            let wanted = state.enabled.load(Ordering::Relaxed) && {
                let games = state.games.lock().map(|g| g.clone()).unwrap_or_default();
                should_rest(&games)
            };
            if wanted != resting {
                resting = wanted;
                if resting {
                    was_visible = window.is_visible().unwrap_or(false);
                    let _ = window.hide();
                } else if was_visible {
                    let _ = window.show();
                }
                let _ = app.emit("resting", resting);
            }
            let hidden = !window.is_visible().unwrap_or(true) || window.is_minimized().unwrap_or(false);
            if hidden != low_memory {
                low_memory = hidden;
                use_little_memory(&window, low_memory);
            }
        }
    });
}

/// A program with a window open right now, for picking games from a list.
#[derive(serde::Serialize)]
pub struct OpenProgram {
    /// File name, lowercase, e.g. "game.exe".
    pub name: String,
    /// The title of one of its windows, so the user recognises it.
    pub title: String,
}

/// Programs with a visible window right now (not Petal itself), for "Add a game".
#[tauri::command]
pub fn open_programs() -> Vec<OpenProgram> {
    open_programs_inner()
}

#[cfg(windows)]
fn open_programs_inner() -> Vec<OpenProgram> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
    };

    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        // Safety: `data` is the Vec passed to EnumWindows below, alive for the whole call.
        unsafe {
            let found = &mut *(data as *mut Vec<(u32, String)>);
            if IsWindowVisible(hwnd) == 0 {
                return 1;
            }
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return 1;
            }
            let mut buf = vec![0u16; len as usize + 1];
            let got = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if got > 0 && pid != std::process::id() {
                found.push((pid, String::from_utf16_lossy(&buf[..got as usize])));
            }
            1
        }
    }

    let mut found: Vec<(u32, String)> = Vec::new();
    unsafe {
        EnumWindows(Some(each), &mut found as *mut _ as LPARAM);
    }
    // Windows' own parts, which are never games.
    const SKIP: [&str; 6] = [
        "explorer.exe",
        "textinputhost.exe",
        "applicationframehost.exe",
        "systemsettings.exe",
        "shellexperiencehost.exe",
        "searchhost.exe",
    ];
    let mut out: Vec<OpenProgram> = Vec::new();
    for (pid, title) in found {
        let Some(name) = program_name(pid) else { continue };
        if SKIP.contains(&name.as_str()) || out.iter().any(|p| p.name == name) {
            continue;
        }
        out.push(OpenProgram { name, title: title.chars().take(80).collect() });
    }
    out.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    out
}

#[cfg(not(windows))]
fn open_programs_inner() -> Vec<OpenProgram> {
    Vec::new()
}

/// Asks the web view to free what memory it can (while hidden), or to go back to normal.
#[cfg(windows)]
fn use_little_memory(window: &WebviewWindow, low: bool) {
    let _ = window.with_webview(move |webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        };
        use windows_core::Interface;
        let level = if low {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
        } else {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
        };
        // Older WebView2 versions don't have this; then nothing happens.
        unsafe {
            if let Ok(core) = webview.controller().CoreWebView2() {
                if let Ok(core) = core.cast::<ICoreWebView2_19>() {
                    let _ = core.SetMemoryUsageTargetLevel(level);
                }
            }
        }
    });
}

#[cfg(not(windows))]
fn use_little_memory(_window: &WebviewWindow, _low: bool) {}

/// The file name of the program that owns a window, lowercase (e.g. "game.exe").
#[cfg(windows)]
fn program_name(pid: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(process);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit(['\\', '/']).next().map(|n| n.to_lowercase())
    }
}

#[cfg(windows)]
fn should_rest(games: &[String]) -> bool {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUERY_USER_NOTIFICATION_STATE, QUNS_BUSY,
        QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId,
    };

    unsafe {
        // 1. Windows' own answer: exclusive full-screen games, and other
        //    full-screen programs.
        let mut state: QUERY_USER_NOTIFICATION_STATE = 0;
        if SHQueryUserNotificationState(&mut state) == 0
            && (state == QUNS_RUNNING_D3D_FULL_SCREEN
                || state == QUNS_BUSY
                || state == QUNS_PRESENTATION_MODE)
        {
            return true;
        }

        // 2. Borderless full-screen games, which Windows doesn't always report:
        //    the window in front exactly covers its monitor.
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == std::process::id() {
            return false;
        }
        // 3. A game the user listed, even when it plays in a window.
        if !games.is_empty() && program_name(pid).is_some_and(|n| games.contains(&n)) {
            return true;
        }
        // The desktop itself also covers the screen; ignore it.
        let mut class = [0u16; 64];
        let len = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
        let class = String::from_utf16_lossy(&class[..len.max(0) as usize]);
        if class == "Progman" || class == "WorkerW" || class == "Shell_TrayWnd" {
            return false;
        }
        let mut rect: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return false;
        }
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return false;
        }
        let m = info.rcMonitor;
        rect.left <= m.left && rect.top <= m.top && rect.right >= m.right && rect.bottom >= m.bottom
    }
}

#[cfg(not(windows))]
fn should_rest(_games: &[String]) -> bool {
    false
}
