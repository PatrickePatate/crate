mod commands;
mod config;
mod covers;
mod db;
mod discogs;
mod media;
mod models;
mod remote;
mod secrets;
mod shortcut;
mod social;
mod deezer;
mod spotify;

use std::sync::Mutex;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::ShortcutState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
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
                    | secrets::migrate(&secrets::Keyring, secrets::DEEZER_SECRET, &mut cfg.deezer_secret)
                    | secrets::migrate(&secrets::Keyring, secrets::DEEZER_TOKEN, &mut cfg.deezer_token)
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
                spotify_liked: Mutex::new(vec![]),
                spotify_liked_error: Mutex::new(None),
                discogs_token: Mutex::new(None),
                social: Mutex::new(social::Social::default()),
            });
            if let Err(e) = shortcut::register(app.handle(), &accel) {
                eprintln!("{e}");
            }

            let playing = MenuItem::with_id(app, "playing", "Rien en lecture", false, None::<&str>)?;
            // Désactivés tant qu'aucun serveur n'est configuré (le rafraîchissement les active).
            let liked = Submenu::with_id(app, "liked", "Titres likés", false)?;
            let friends = Submenu::with_id(app, "friends", "Potes", false)?;
            let incognito = CheckMenuItem::with_id(app, "incognito", "Incognito", false, false, None::<&str>)?;
            let dnd = CheckMenuItem::with_id(app, "dnd", "Ne pas déranger", false, false, None::<&str>)?;
            app.manage(social::TrayItems { friends: friends.clone(), incognito: incognito.clone(), dnd: dnd.clone(), dot: Default::default() });
            let menu = Menu::with_items(
                app,
                &[
                    &playing,
                    &liked,
                    &PredefinedMenuItem::separator(app)?,
                    &friends,
                    &incognito,
                    &dnd,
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
                    "incognito" | "dnd" => {
                        // La case est déjà basculée par le système : on envoie son nouvel état.
                        let (app, id) = (app.clone(), event.id.as_ref().to_string());
                        tauri::async_runtime::spawn(async move {
                            let items = app.state::<social::TrayItems>();
                            let item = if id == "incognito" { &items.incognito } else { &items.dnd };
                            let on = item.is_checked().unwrap_or(false);
                            let state = app.state::<commands::AppState>();
                            let (i, d) = if id == "incognito" { (Some(on), None) } else { (None, Some(on)) };
                            let res = match commands::remote_of(&state) {
                                Ok(Some(r)) => r.set_status(&state.http, i, d).await,
                                _ => Ok(()),
                            };
                            if let Err(e) = res {
                                eprintln!("modes : {e}");
                            }
                        });
                    }
                    id if id.starts_with("liked:") => {
                        let (app, uri) = (app.clone(), id["liked:".len()..].to_string());
                        tauri::async_runtime::spawn(async move {
                            let state = app.state::<commands::AppState>();
                            if let Err(e) = commands::spotify_start(&state, serde_json::json!({ "uris": [uri] })).await {
                                eprintln!("titre liké : {}", String::from(e));
                            }
                        });
                    }
                    id if id.starts_with("friend:") => {
                        if let Some(w) = app.get_webview_window("main") {
                            shortcut::show(&w);
                            let (w, handle) = (w.clone(), id["friend:".len()..].to_string());
                            // Après « palette-shown », qui remet la palette à zéro.
                            tauri::async_runtime::spawn(async move {
                                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                                let _ = w.emit("open-chat", handle);
                            });
                        }
                    }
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
            social::spawn_refresh(app.handle().clone());
            spawn_tray_now_playing(app.handle().clone(), playing, liked);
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
            commands::spotify_liked,
            commands::spotify_play_uri,
            commands::spotify_now_playing,
            commands::deezer_status,
            commands::set_deezer_credentials,
            commands::deezer_connect,
            commands::deezer_disconnect,
            commands::deezer_find_albums,
            commands::deezer_open,
            commands::get_social_status,
            commands::set_social_status,
            commands::list_friends,
            commands::get_messages,
            commands::send_message,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Keeps the tray menu's first line and tooltip in sync with what plays (Spotify, else the OS player),
/// and publishes it to friends.
fn spawn_tray_now_playing(app: tauri::AppHandle, item: MenuItem<tauri::Wry>, liked: Submenu<tauri::Wry>) {
    tauri::async_runtime::spawn(async move {
        let mut last = String::new();
        let (mut tick, mut shown_liked) = (0u32, Vec::<spotify::LikedTrack>::new());
        let mut presence = social::PresenceSync::default();
        loop {
            let state = app.state::<commands::AppState>();
            let np = commands::now_playing_any(&state).await;
            presence.push(&state, np.as_ref()).await;
            // Titres likés toutes les minutes (scope user-library-read : reconnecter Spotify si absent).
            if tick % 6 == 0 {
                let cache = state.config_path.with_file_name("spotify_liked.json");
                let fetched = commands::spotify_call(&state, reqwest::Method::GET, "/me/tracks?limit=50", None)
                    .await
                    .map_err(String::from);
                let err = fetched.as_ref().err().cloned();
                if let Some(e) = &err {
                    eprintln!("titres likés : {e}");
                }
                state.spotify_liked_error.lock().map(|mut x| *x = err).ok();
                let fetched = fetched.ok().map(|v| v.map(|v| spotify::map_saved_tracks(&v)).unwrap_or_default());
                // Hors ligne ou token expiré : on garde le cache disque plutôt que vider le menu.
                let tracks = match fetched {
                    Some(t) => {
                        if t != shown_liked {
                            let _ = std::fs::write(&cache, serde_json::to_vec(&t).unwrap_or_default());
                        }
                        t
                    }
                    None if tick == 0 => std::fs::read(&cache).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(),
                    None => shown_liked.clone(),
                };
                if tracks != shown_liked {
                    for it in liked.items().unwrap_or_default() {
                        let _ = liked.remove(&it);
                    }
                    for t in tracks.iter().take(15) {
                        if let Ok(it) = MenuItem::with_id(&app, format!("liked:{}", t.uri), t.label(), true, None::<&str>) {
                            let _ = liked.append(&it);
                        }
                    }
                    let _ = liked.set_enabled(!tracks.is_empty());
                    state.spotify_liked.lock().map(|mut l| l.clone_from(&tracks)).ok();
                    shown_liked = tracks;
                }
            }
            tick += 1;
            let unread = state.social.lock().map(|s| s.unread).unwrap_or(0);
            let line = match &np {
                Some(n) if n.is_playing => format!("▶ {} — {}", n.artist, n.track),
                Some(n) => format!("⏸ {} — {}", n.artist, n.track),
                None => "Rien en lecture".to_string(),
            };
            let key = format!("{line}\u{0}{unread}");
            if key != last {
                let _ = item.set_text(&line);
                if let Some(tray) = app.tray_by_id("crate") {
                    let mut tip = if np.is_some() { format!("Crate · {line}") } else { "Crate".to_string() };
                    if unread > 0 {
                        tip += &format!(" · {unread} message{} non lu{}", if unread > 1 { "s" } else { "" }, if unread > 1 { "s" } else { "" });
                    }
                    let _ = tray.set_tooltip(Some(tip));
                }
                last = key;
            }
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
    });
}
