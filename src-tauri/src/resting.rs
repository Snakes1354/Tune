//! Resting: while a full-screen program (usually a game) is in front,
//! Petal hides its window so it stops drawing, and keeps the music playing.
//! When the program closes, Petal comes back if it was showing before.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};

/// How often to check. Each check is a couple of cheap system calls.
const CHECK_EVERY: Duration = Duration::from_secs(2);

pub struct RestingState {
    pub enabled: AtomicBool,
}

#[tauri::command]
pub fn set_auto_rest(state: tauri::State<'_, Arc<RestingState>>, enabled: bool) {
    state.enabled.store(enabled, Ordering::Relaxed);
}

pub fn start(app: AppHandle, state: Arc<RestingState>) {
    std::thread::spawn(move || {
        let mut resting = false;
        let mut was_visible = false;
        loop {
            std::thread::sleep(CHECK_EVERY);
            let wanted = state.enabled.load(Ordering::Relaxed) && full_screen_program_in_front();
            if wanted == resting {
                continue;
            }
            resting = wanted;
            let Some(window) = app.get_webview_window("main") else { continue };
            if resting {
                was_visible = window.is_visible().unwrap_or(false);
                let _ = window.hide();
            } else if was_visible {
                let _ = window.show();
            }
            let _ = app.emit("resting", resting);
        }
    });
}

#[cfg(windows)]
fn full_screen_program_in_front() -> bool {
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
fn full_screen_program_in_front() -> bool {
    false
}
