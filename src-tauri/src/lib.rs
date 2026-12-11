mod library;
mod resting;
mod spotify;
mod storage;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use tauri::http::{Response, StatusCode};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};

/// Brings the main window back from the tray.
fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Really quits (closing the window only hides it to the tray).
#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show Petal", true, None::<&str>)?;
    let play = MenuItem::with_id(app, "playPause", "Play / Pause", true, None::<&str>)?;
    let next = MenuItem::with_id(app, "next", "Next", true, None::<&str>)?;
    let prev = MenuItem::with_id(app, "previous", "Previous", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Petal", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&show, &sep, &play, &next, &prev, &sep, &quit])?;

    let mut tray = TrayIconBuilder::with_id("petal")
        .tooltip("Petal")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main(app),
            "quit" => app.exit(0),
            // Playback lives in the webview, so pass the button on to it.
            action => {
                let _ = app.emit("control", action.to_string());
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let resting_state = Arc::new(resting::RestingState { enabled: AtomicBool::new(true) });

    tauri::Builder::default()
        // Opening Petal a second time just brings the first one forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(spotify::SpotifyState::new())
        // cover://<file path> serves a Local File's Cover Art, read on demand
        // so pictures are never all held in memory at once.
        .register_asynchronous_uri_scheme_protocol("cover", |_ctx, request, responder| {
            let raw = request.uri().path().trim_start_matches('/').to_string();
            std::thread::spawn(move || {
                let decoded = percent_encoding::percent_decode_str(&raw)
                    .decode_utf8_lossy()
                    .into_owned();
                let response = match library::cover_art(&PathBuf::from(decoded)) {
                    Some((bytes, mime)) => Response::builder()
                        .header("Content-Type", mime)
                        .header("Cache-Control", "max-age=86400")
                        .body(bytes),
                    None => Response::builder().status(StatusCode::NOT_FOUND).body(Vec::new()),
                };
                responder.respond(response.unwrap_or_else(|_| Response::new(Vec::new())));
            });
        })
        .manage(resting_state.clone())
        .setup(move |app| {
            build_tray(app.handle())?;
            resting::start(app.handle().clone(), resting_state.clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            // The close button hides Petal to the tray; music keeps playing.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            quit_app,
            storage::load_json,
            storage::save_json,
            library::scan_music_folder,
            library::allow_picture,
            resting::set_auto_rest,
            spotify::spotify_sign_in,
            spotify::spotify_token,
            spotify::spotify_sign_out,
            spotify::computer_name,
            spotify::start_spotify_app,
            spotify::set_spotify_app_hidden,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Petal");
}
