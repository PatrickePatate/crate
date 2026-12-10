mod commands;
mod config;
mod covers;
mod db;
mod discogs;
mod models;
mod remote;
mod secrets;
mod shortcut;
mod spotify;

use std::sync::Mutex;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::ShortcutState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        shortcut::toggle_overlay(app);
                    }
                })
                .build(),
        )
        .manage(shortcut::ActiveShortcut::default())
        .on_window_event(|window, event| {
            // L'overlay ne se ferme jamais : elle se cache (l'app vit dans la barre système).
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    if let Some(w) = window.app_handle().get_webview_window("main") {
                        shortcut::hide(&w);
                    }
                }
            }
        })
        .setup(|app| {
            let app_data = app.path().app_data_dir().map_err(|e| e.to_string())?;
            let covers_dir = app_data.join("covers");
            std::fs::create_dir_all(&covers_dir).map_err(|e| e.to_string())?;
            let conn = db::init(&app_data.join("crate.db"))?;
            let config_path = config::resolve_config_path(app.handle());
            // Secrets encore en clair (anciennes versions) : déplacés vers le trousseau.
            if let Ok(mut cfg) = config::load(&config_path) {
                let moved = secrets::migrate(&secrets::Keyring, secrets::DISCOGS_TOKEN, &mut cfg.discogs_token)
                    | secrets::migrate(&secrets::Keyring, secrets::SPOTIFY_REFRESH, &mut cfg.spotify_refresh_token)
                    | secrets::migrate(&secrets::Keyring, secrets::SERVER_TOKEN, &mut cfg.server_token);
                if moved {
                    if let Err(e) = config::save(&config_path, &cfg) {
                        eprintln!("migration des secrets : {e}");
                    }
                }
            }
            let accel = config::load(&config_path)
                .ok()
                .and_then(|c| c.shortcut)
                .unwrap_or_else(|| shortcut::DEFAULT.into());
            app.manage(commands::AppState {
                db: Mutex::new(conn),
                http: reqwest::Client::new(),
                config_path,
                covers_dir,
                spotify_token: Mutex::new(None),
                discogs_token: Mutex::new(None),
            });
            if let Err(e) = shortcut::register(app.handle(), &accel) {
                eprintln!("{e}");
            }

            let playing = MenuItem::with_id(app, "playing", "Rien en lecture", false, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[
                    &playing,
                    &PredefinedMenuItem::separator(app)?,
                    &MenuItem::with_id(app, "open", "Ouvrir Crate", true, None::<&str>)?,
                    &PredefinedMenuItem::separator(app)?,
                    &MenuItem::with_id(app, "quit", "Quitter Crate", true, None::<&str>)?,
                ],
            )?;
            TrayIconBuilder::with_id("crate")
                // Pochette de vinyle claire, lisible sur la barre sombre de GNOME.
                .icon(tauri::image::Image::from_bytes(include_bytes!("../icons/tray/tray.png"))?)
                .tooltip("Crate")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => shortcut::toggle_overlay(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        shortcut::toggle_overlay(tray.app_handle());
                    }
                })
                .build(app)?;
            spawn_tray_now_playing(app.handle().clone(), playing);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::discogs_search,
            commands::discogs_search_barcode,
            commands::discogs_release,
            commands::get_server,
            commands::set_server,
            commands::remote_connect,
            commands::disconnect_server,
            commands::push_local_to_server,
            commands::import_discogs_collection,
            commands::add_vinyl,
            commands::list_vinyls,
            commands::get_vinyl,
            commands::update_vinyl,
            commands::delete_vinyl,
            commands::set_spotify_album,
            commands::get_settings,
            commands::set_discogs_token,
            commands::set_shortcut,
            commands::hide_overlay,
            commands::get_autostart,
            commands::set_autostart,
            commands::spotify_status,
            commands::set_spotify_client_id,
            commands::server_theme,
            commands::recent_plays,
            commands::list_collections,
            commands::create_collection,
            commands::set_vinyl_collections,
            commands::vinyl_plays,
            commands::set_server_theme,
            commands::spotify_connect,
            commands::spotify_disconnect,
            commands::spotify_find_albums,
            commands::spotify_play,
            commands::spotify_control,
            commands::spotify_now_playing,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Keeps the tray menu's first line and tooltip in sync with Spotify, even while the overlay is hidden.
fn spawn_tray_now_playing(app: tauri::AppHandle, item: MenuItem<tauri::Wry>) {
    tauri::async_runtime::spawn(async move {
        let mut last = String::new();
        loop {
            let np = commands::spotify_now_playing(app.state::<commands::AppState>()).await.ok().flatten();
            let line = match &np {
                Some(n) if n.is_playing => format!("▶ {} — {}", n.artist, n.track),
                Some(n) => format!("⏸ {} — {}", n.artist, n.track),
                None => "Rien en lecture".to_string(),
            };
            if line != last {
                let _ = item.set_text(&line);
                if let Some(tray) = app.tray_by_id("crate") {
                    let tip = if np.is_some() { format!("Crate · {line}") } else { "Crate".to_string() };
                    let _ = tray.set_tooltip(Some(tip));
                }
                last = line;
            }
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
    });
}
