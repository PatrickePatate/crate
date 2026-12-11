use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::Connection;
use tauri::State;

use crate::models::*;
use crate::remote::{self, Remote};
use crate::secrets::{self, Keyring};
use crate::{config, covers, db, deezer, discogs::DiscogsClient, shortcut, spotify};
use tauri::{AppHandle, Emitter, Manager};

pub struct AppState {
    pub db: Mutex<Connection>,
    pub http: reqwest::Client,
    pub config_path: PathBuf,
    pub covers_dir: PathBuf,
    /// Access token Spotify en mémoire (le refresh token, lui, est dans la config).
    pub spotify_token: Mutex<Option<(String, std::time::Instant)>>,
    /// Derniers titres likés, rafraîchis par la boucle de la barre système.
    pub spotify_liked: Mutex<Vec<spotify::LikedTrack>>,
    /// Dernière erreur de récupération des titres likés (scope manquant, etc.).
    pub spotify_liked_error: Mutex<Option<String>>,
    /// Token Discogs partagé par le serveur, gardé le temps de la session (jamais écrit en local).
    pub discogs_token: Mutex<Option<String>>,
    /// Modes du compte et messages non lus, tels que vus au dernier rafraîchissement.
    pub social: Mutex<crate::social::Social>,
}

/// Token Discogs : le local d'abord, sinon celui du serveur (un seul token Discogs par compte).
async fn discogs_token(state: &AppState) -> Result<Option<String>, String> {
    let cfg = config::load(&state.config_path)?;
    if let Some(t) = secrets::read(&Keyring, secrets::DISCOGS_TOKEN, &cfg.discogs_token) {
        return Ok(Some(t));
    }
    let Some(remote) = remote_of(state)? else { return Ok(None) };
    if let Some(t) = state.discogs_token.lock().map_err(|e| e.to_string())?.clone() {
        return Ok(Some(t));
    }
    let token = remote.discogs_token(&state.http).await?;
    *state.discogs_token.lock().map_err(|e| e.to_string())? = token.clone();
    Ok(token)
}

async fn discogs_client(state: &AppState) -> Result<DiscogsClient, String> {
    let token = discogs_token(state)
        .await?
        .ok_or("Token Discogs non configuré : ouvre la palette (icône Crate ou raccourci global) → « Réglages : token Discogs ».")?;
    DiscogsClient::new(&token)
}

#[tauri::command]
pub async fn discogs_search(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<DiscogsSearchResult>, String> {
    discogs_client(&state).await?.search(&query).await
}

#[tauri::command]
pub async fn add_vinyl(state: State<'_, AppState>, input: NewVinyl) -> Result<Vinyl, String> {
    let client = discogs_client(&state).await?;
    insert_release(&state, &client, input).await
}

/// Fiche d'un pressage Discogs, pour la consulter sans l'ajouter.
#[tauri::command]
pub async fn discogs_release(state: State<'_, AppState>, id: i64) -> Result<crate::models::DiscogsRelease, String> {
    discogs_client(&state).await?.release(id).await
}

async fn insert_release(state: &AppState, client: &DiscogsClient, input: NewVinyl) -> Result<Vinyl, String> {
    let rel = client.release(input.discogs_id).await?;

    let mut record = NewVinylRecord {
        discogs_id: rel.id,
        artist: rel.artist,
        title: rel.title,
        year: rel.year,
        label: rel.label,
        genres: rel.genres,
        cover_path: None,
        tracklist: rel.tracklist,
        purchase_date: input.purchase_date,
        condition: input.condition,
        notes: input.notes,
    };
    // Collection sur le serveur : il télécharge lui-même la pochette Discogs.
    if let Some(r) = remote_of(state)? {
        return r.insert(&state.http, &record, rel.cover_image.as_deref(), None).await;
    }

    // Pochette téléchargée en cache local (un échec ne bloque pas l'ajout).
    record.cover_path = match &rel.cover_image {
        Some(url) => {
            let dest = covers::cover_path_for(&state.covers_dir, rel.id);
            if let Err(e) = covers::download(&state.http, url, &dest).await {
                eprintln!("cache pochette: {e}");
            }
            Some(dest.to_string_lossy().to_string())
        }
        None => None,
    };
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::insert(&conn, &record)
}

#[tauri::command]
pub async fn discogs_search_barcode(
    state: State<'_, AppState>,
    barcode: String,
) -> Result<Vec<DiscogsSearchResult>, String> {
    let code: String = barcode.chars().filter(|c| c.is_ascii_digit()).collect();
    if !(8..=14).contains(&code.len()) {
        return Err("Code-barres invalide (8 à 14 chiffres attendus).".into());
    }
    discogs_client(&state).await?.search_barcode(&code).await
}

#[derive(Clone, serde::Serialize)]
struct ImportProgress {
    done: usize,
    total: usize,
    current: String,
}

/// Importe les disques de la collection Discogs absents de Crate. Discogs limite à
/// 60 requêtes/min : une release par seconde, progression envoyée à l'overlay.
#[tauri::command]
pub async fn import_discogs_collection(app: AppHandle, state: State<'_, AppState>) -> Result<usize, String> {
    let client = discogs_client(&state).await?;
    let user = client.username().await?;
    let mut ids = vec![];
    let mut page = 1;
    loop {
        let (mut chunk, pages) = client.collection_page(&user, page).await?;
        ids.append(&mut chunk);
        if page >= pages {
            break;
        }
        page += 1;
    }
    let known: std::collections::HashSet<i64> =
        list(&state, &VinylFilters::default()).await?.into_iter().map(|v| v.discogs_id).collect();
    ids.retain(|id| !known.contains(id));
    ids.dedup();
    let total = ids.len();
    let mut imported = 0;
    for (i, id) in ids.into_iter().enumerate() {
        tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
        let input = NewVinyl { discogs_id: id, purchase_date: None, condition: None, notes: None };
        let current = match insert_release(&state, &client, input).await {
            Ok(v) => {
                imported += 1;
                format!("{} — {}", v.artist, v.title)
            }
            // Un disque en échec n'arrête pas l'import des autres.
            Err(e) => format!("release {id} ignorée : {e}"),
        };
        let _ = app.emit("import-progress", ImportProgress { done: i + 1, total, current });
    }
    Ok(imported)
}

#[tauri::command]
pub async fn list_vinyls(
    state: State<'_, AppState>,
    filters: Option<VinylFilters>,
) -> Result<Vec<Vinyl>, String> {
    list(&state, &filters.unwrap_or_default()).await
}

async fn list(state: &AppState, f: &VinylFilters) -> Result<Vec<Vinyl>, String> {
    if let Some(r) = remote_of(state)? {
        return r.list(&state.http, f).await;
    }
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list(&conn, f)
}

async fn get(state: &AppState, id: i64) -> Result<Option<Vinyl>, String> {
    if let Some(r) = remote_of(state)? {
        return r.get(&state.http, id).await;
    }
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get(&conn, id)
}

async fn store_spotify_album(state: &AppState, id: i64, album_id: Option<String>) -> Result<Option<Vinyl>, String> {
    if let Some(r) = remote_of(state)? {
        return r.set_spotify(&state.http, id, album_id).await;
    }
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::set_spotify_album(&conn, id, album_id)
}

#[tauri::command]
pub async fn get_vinyl(state: State<'_, AppState>, id: i64) -> Result<Option<Vinyl>, String> {
    get(&state, id).await
}

#[tauri::command]
pub async fn update_vinyl(
    state: State<'_, AppState>,
    id: i64,
    update: VinylUpdate,
) -> Result<Option<Vinyl>, String> {
    if let Some(r) = remote_of(&state)? {
        return r.update(&state.http, id, &update).await;
    }
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update(&conn, id, &update)
}

#[tauri::command]
pub async fn delete_vinyl(state: State<'_, AppState>, id: i64) -> Result<bool, String> {
    if let Some(r) = remote_of(&state)? {
        return r.delete(&state.http, id).await;
    }
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let existing = db::get(&conn, id)?;
    let removed = db::delete(&conn, id)?;
    if removed {
        if let Some(path) = existing.and_then(|v| v.cover_path) {
            let _ = std::fs::remove_file(path);
        }
    }
    Ok(removed)
}

#[tauri::command]
pub async fn set_spotify_album(
    state: State<'_, AppState>,
    id: i64,
    album_id: Option<String>,
) -> Result<Option<Vinyl>, String> {
    store_spotify_album(&state, id, album_id).await
}

#[derive(serde::Serialize)]
pub struct Settings {
    pub discogs_token_set: bool,
    /// Raccourci actif tel que décrit par le système (None tant qu'il n'est pas lié).
    pub shortcut: Option<String>,
    /// Sous Wayland le raccourci se change dans les réglages du bureau, pas dans l'app.
    pub shortcut_managed_by_desktop: bool,
}

#[tauri::command]
pub async fn get_settings(
    state: State<'_, AppState>,
    active: State<'_, shortcut::ActiveShortcut>,
) -> Result<Settings, String> {
    Ok(Settings {
        discogs_token_set: discogs_token(&state).await.ok().flatten().is_some(),
        shortcut: active.0.lock().map_err(|e| e.to_string())?.clone(),
        shortcut_managed_by_desktop: shortcut::is_wayland(),
    })
}

/// Vérifie le token auprès de Discogs avant de l'enregistrer.
#[tauri::command]
pub async fn set_discogs_token(state: State<'_, AppState>, token: String) -> Result<(), String> {
    let token = token.trim().to_string();
    if token.is_empty() {
        return Err("Token vide".into());
    }
    DiscogsClient::new(&token)?
        .search("test")
        .await
        .map_err(|e| format!("Token refusé par Discogs : {e}"))?;
    let mut cfg = config::load(&state.config_path)?;
    secrets::write(&Keyring, secrets::DISCOGS_TOKEN, Some(&token), &mut cfg.discogs_token);
    config::save(&state.config_path, &cfg)?;
    if let Some(remote) = remote_of(&state)? {
        remote.set_discogs_token(&state.http, Some(&token)).await?;
        *state.discogs_token.lock().map_err(|e| e.to_string())? = Some(token);
    }
    Ok(())
}

/// Change le raccourci global ; en cas d'échec, l'ancien est remis en place.
#[tauri::command]
pub async fn set_shortcut(app: AppHandle, state: State<'_, AppState>, accel: String) -> Result<(), String> {
    if shortcut::is_wayland() {
        return Err("Sous Wayland, change le raccourci dans Paramètres → Clavier → Raccourcis (applications).".into());
    }
    let mut cfg = config::load(&state.config_path)?;
    let previous = cfg.shortcut.clone().unwrap_or_else(|| shortcut::DEFAULT.into());
    if let Err(e) = shortcut::register(&app, accel.trim()) {
        let _ = shortcut::register(&app, &previous);
        return Err(e);
    }
    cfg.shortcut = Some(accel.trim().to_string());
    config::save(&state.config_path, &cfg)
}

#[tauri::command]
pub fn hide_overlay(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        shortcut::hide(&w);
    }
}

// ───────────── Spotify ─────────────

#[derive(serde::Serialize)]
pub struct SpotifyStatus {
    pub client_id_set: bool,
    /// Un Client ID perso est enregistré (il prime sur celui du serveur).
    pub own_client_id: bool,
    pub connected: bool,
    /// URI à déclarer dans le dashboard Spotify (sans port).
    pub redirect_uri: &'static str,
}

#[tauri::command]
pub async fn spotify_status(state: State<'_, AppState>) -> Result<SpotifyStatus, String> {
    let cfg = config::load(&state.config_path)?;
    Ok(SpotifyStatus {
        client_id_set: spotify_client_id(&state).await?.is_some(),
        own_client_id: cfg.spotify_client_id.as_deref().is_some_and(|c| !c.trim().is_empty()),
        connected: secrets::read(&Keyring, secrets::SPOTIFY_REFRESH, &cfg.spotify_refresh_token).is_some(),
        redirect_uri: spotify::REGISTERED_REDIRECT_URI,
    })
}

/// Vide = retire l'ID perso (retour à celui du serveur, s'il y en a un).
#[tauri::command]
pub async fn set_spotify_client_id(state: State<'_, AppState>, client_id: String) -> Result<(), String> {
    let id = client_id.trim();
    if !id.is_empty() && !valid_spotify_id(id) {
        return Err("Client ID invalide : 32 caractères hexadécimaux attendus (dashboard Spotify → ton app).".into());
    }
    let mut cfg = config::load(&state.config_path)?;
    let new = (!id.is_empty()).then(|| id.to_string());
    if cfg.spotify_client_id != new {
        // Un token n'est valable que pour l'app qui l'a émis.
        secrets::write(&Keyring, secrets::SPOTIFY_REFRESH, None, &mut cfg.spotify_refresh_token);
        *state.spotify_token.lock().map_err(|e| e.to_string())? = None;
    }
    cfg.spotify_client_id = new;
    config::save(&state.config_path, &cfg)
}

fn valid_spotify_id(id: &str) -> bool {
    id.len() == 32 && id.chars().all(|c| c.is_ascii_hexdigit())
}

/// Ouvre la page d'autorisation Spotify et attend le retour sur un port local libre.
#[tauri::command]
pub async fn spotify_connect(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let client_id = spotify_client_id(&state)
        .await?
        .ok_or("Renseigne d'abord le Client ID Spotify (Réglages : Spotify).")?;
    let pkce = spotify::pkce()?;
    let (listener, port) = spotify::listen(spotify::REDIRECT_PORT)?;
    let redirect_uri = spotify::redirect_uri(port);
    let expected = pkce.state.clone();
    let waiter = tauri::async_runtime::spawn_blocking(move || spotify::wait_for_callback(listener, &expected, "code", "Crate est connect\u{e9} \u{e0} Spotify. Tu peux fermer cet onglet."));
    app.opener()
        .open_url(spotify::authorize_url(&client_id, &pkce, &redirect_uri), None::<&str>)
        .map_err(|e| e.to_string())?;
    let code = waiter.await.map_err(|e| e.to_string())??;
    let tokens = spotify::exchange_code(&state.http, &client_id, &code, &pkce.verifier, &redirect_uri).await?;
    let mut cfg = config::load(&state.config_path)?;
    let refresh = tokens.refresh.ok_or("Spotify n'a pas renvoyé de refresh token")?;
    secrets::write(&Keyring, secrets::SPOTIFY_REFRESH, Some(&refresh), &mut cfg.spotify_refresh_token);
    config::save(&state.config_path, &cfg)?;
    *state.spotify_token.lock().map_err(|e| e.to_string())? = Some((tokens.access, tokens.expires_at));
    Ok(())
}

// ───────────── Deezer (app id + secret perso uniquement) ─────────────

#[derive(serde::Serialize)]
pub struct DeezerStatus {
    pub app_id_set: bool,
    pub connected: bool,
    /// URI à déclarer dans l'app Deezer.
    pub redirect_uri: &'static str,
}

#[tauri::command]
pub fn deezer_status(state: State<'_, AppState>) -> Result<DeezerStatus, String> {
    let cfg = config::load(&state.config_path)?;
    Ok(DeezerStatus {
        app_id_set: cfg.deezer_app_id.as_deref().is_some_and(|c| !c.trim().is_empty())
            && secrets::read(&Keyring, secrets::DEEZER_SECRET, &cfg.deezer_secret).is_some(),
        connected: secrets::read(&Keyring, secrets::DEEZER_TOKEN, &cfg.deezer_token).is_some(),
        redirect_uri: deezer::REGISTERED_REDIRECT_URI,
    })
}

/// App id et secret vides = retrait. Tout changement invalide le jeton (il est lié à l'app).
#[tauri::command]
pub fn set_deezer_credentials(state: State<'_, AppState>, app_id: String, secret: String) -> Result<(), String> {
    let (id, secret) = (app_id.trim(), secret.trim());
    if id.is_empty() != secret.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("App ID (chiffres) et secret requis tous les deux (developers.deezer.com → My Apps).".into());
    }
    let mut cfg = config::load(&state.config_path)?;
    secrets::write(&Keyring, secrets::DEEZER_TOKEN, None, &mut cfg.deezer_token);
    secrets::write(&Keyring, secrets::DEEZER_SECRET, (!secret.is_empty()).then_some(secret), &mut cfg.deezer_secret);
    cfg.deezer_app_id = (!id.is_empty()).then(|| id.to_string());
    config::save(&state.config_path, &cfg)
}

#[tauri::command]
pub async fn deezer_connect(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let mut cfg = config::load(&state.config_path)?;
    let (Some(app_id), Some(secret)) = (cfg.deezer_app_id.clone(), secrets::read(&Keyring, secrets::DEEZER_SECRET, &cfg.deezer_secret)) else {
        return Err("Renseigne d'abord l'App ID et le secret Deezer (Réglages : Deezer).".into());
    };
    let nonce = spotify::pkce()?.state;
    let (listener, port) = spotify::listen(deezer::REDIRECT_PORT)?;
    let expected = nonce.clone();
    let waiter = tauri::async_runtime::spawn_blocking(move || spotify::wait_for_callback(listener, &expected, "code", "Crate est connect\u{e9} \u{e0} Deezer. Tu peux fermer cet onglet."));
    app.opener()
        .open_url(deezer::authorize_url(&app_id, &deezer::redirect_uri(port), &nonce), None::<&str>)
        .map_err(|e| e.to_string())?;
    let code = waiter.await.map_err(|e| e.to_string())??;
    let token = deezer::exchange_code(&state.http, &app_id, &secret, &code).await?;
    secrets::write(&Keyring, secrets::DEEZER_TOKEN, Some(&token), &mut cfg.deezer_token);
    config::save(&state.config_path, &cfg)
}

#[tauri::command]
pub fn deezer_disconnect(state: State<'_, AppState>) -> Result<(), String> {
    let mut cfg = config::load(&state.config_path)?;
    secrets::write(&Keyring, secrets::DEEZER_TOKEN, None, &mut cfg.deezer_token);
    config::save(&state.config_path, &cfg)
}

#[tauri::command]
pub async fn deezer_find_albums(state: State<'_, AppState>, id: i64) -> Result<Vec<deezer::AlbumMatch>, String> {
    let v = vinyl_or_err(&state, id).await?;
    deezer::find_albums(&state.http, &v.artist, &v.title).await
}

/// Ouvre l'album dans Deezer (meilleure correspondance, ou celui choisi), faute d'API de lecture.
#[tauri::command]
pub async fn deezer_open(app: AppHandle, state: State<'_, AppState>, id: i64, album_id: Option<String>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let album_id = match album_id {
        Some(a) => a,
        None => {
            let v = vinyl_or_err(&state, id).await?;
            deezer::find_albums(&state.http, &v.artist, &v.title).await?.into_iter().next().map(|a| a.id)
                .ok_or_else(|| format!("Aucun album Deezer trouvé pour {} — {}", v.artist, v.title))?
        }
    };
    app.opener().open_url(deezer::album_url(&album_id), None::<&str>).map_err(|e| e.to_string())
}

/// Le Client ID perso (prioritaire), sinon celui de l'app Spotify partagée par le serveur Crate.
/// Le partagé n'est jamais copié dans la config : il ne doit pas passer pour un ID perso.
async fn spotify_client_id(state: &AppState) -> Result<Option<String>, String> {
    let cfg = config::load(&state.config_path)?;
    if let Some(id) = cfg.spotify_client_id.clone().filter(|c| !c.trim().is_empty()) {
        return Ok(Some(id));
    }
    let Some(remote) = remote_of(state)? else { return Ok(None) };
    match remote.me(&state.http).await {
        Ok(me) => {
            let shared = me.and_then(|p| p.spotify_client_id);
            // Gardé à part de l'id perso : sert hors ligne, sans masquer un changement côté serveur.
            if cfg.spotify_shared_client_id != shared {
                let mut cfg = cfg;
                cfg.spotify_shared_client_id = shared.clone();
                config::save(&state.config_path, &cfg)?;
            }
            Ok(shared)
        }
        Err(_) => Ok(cfg.spotify_shared_client_id),
    }
}

#[tauri::command]
pub async fn spotify_disconnect(state: State<'_, AppState>) -> Result<(), String> {
    let mut cfg = config::load(&state.config_path)?;
    secrets::write(&Keyring, secrets::SPOTIFY_REFRESH, None, &mut cfg.spotify_refresh_token);
    config::save(&state.config_path, &cfg)?;
    *state.spotify_token.lock().map_err(|e| e.to_string())? = None;
    Ok(())
}

async fn spotify_access_token(state: &AppState, force_refresh: bool) -> Result<String, String> {
    if !force_refresh {
        if let Some((token, exp)) = state.spotify_token.lock().map_err(|e| e.to_string())?.clone() {
            if exp > std::time::Instant::now() {
                return Ok(token);
            }
        }
    }
    let cfg = config::load(&state.config_path)?;
    let refresh = secrets::read(&Keyring, secrets::SPOTIFY_REFRESH, &cfg.spotify_refresh_token);
    let (Some(client_id), Some(refresh)) = (spotify_client_id(state).await?, refresh) else {
        return Err("Spotify n'est pas connecté : palette → « Spotify : connecter ».".into());
    };
    let tokens = spotify::refresh(&state.http, &client_id, &refresh).await?;
    // Spotify peut faire tourner le refresh token : on garde le nouveau.
    if let Some(new_refresh) = tokens.refresh.filter(|r| *r != refresh) {
        let mut cfg = cfg;
        secrets::write(&Keyring, secrets::SPOTIFY_REFRESH, Some(&new_refresh), &mut cfg.spotify_refresh_token);
        config::save(&state.config_path, &cfg)?;
    }
    *state.spotify_token.lock().map_err(|e| e.to_string())? = Some((tokens.access.clone(), tokens.expires_at));
    Ok(tokens.access)
}

/// Lance la lecture ; sans appareil actif, sur l'ordinateur de préférence.
pub(crate) async fn spotify_start(state: &AppState, body: serde_json::Value) -> Result<(), spotify::ApiError> {
    match spotify_call(state, reqwest::Method::PUT, "/me/player/play", Some(body.clone())).await {
        Err(spotify::ApiError::NoActiveDevice) => {
            let devices = spotify_call(state, reqwest::Method::GET, "/me/player/devices", None).await?;
            let device = devices.as_ref().and_then(spotify::pick_device).ok_or(spotify::ApiError::NoActiveDevice)?;
            spotify_call(state, reqwest::Method::PUT, &format!("/me/player/play?device_id={device}"), Some(body)).await?;
            Ok(())
        }
        other => other.map(|_| ()),
    }
}

/// Appel API avec un nouvel essai après rafraîchissement si le token a été révoqué entre-temps.
pub(crate) async fn spotify_call(
    state: &AppState,
    method: reqwest::Method,
    path: &str,
    body: Option<serde_json::Value>,
) -> Result<Option<serde_json::Value>, spotify::ApiError> {
    let token = spotify_access_token(state, false).await.map_err(spotify::ApiError::Other)?;
    match spotify::call(&state.http, &token, method.clone(), path, body.clone()).await {
        Err(spotify::ApiError::Unauthorized) => {
            let token = spotify_access_token(state, true).await.map_err(spotify::ApiError::Other)?;
            spotify::call(&state.http, &token, method, path, body).await
        }
        other => other,
    }
}

async fn vinyl_or_err(state: &AppState, id: i64) -> Result<Vinyl, String> {
    get(state, id).await?.ok_or_else(|| format!("Vinyle {id} introuvable"))
}

#[tauri::command]
pub async fn spotify_find_albums(state: State<'_, AppState>, id: i64) -> Result<Vec<spotify::AlbumMatch>, String> {
    let v = vinyl_or_err(&state, id).await?;
    find_albums(&state, &v.artist, &v.title).await
}

async fn find_albums(state: &AppState, artist: &str, title: &str) -> Result<Vec<spotify::AlbumMatch>, String> {
    let search = |q: String| async move {
        let mut url = url::Url::parse("https://x/search").expect("URL fixe");
        url.query_pairs_mut().append_pair("q", &q).append_pair("type", "album").append_pair("limit", "10");
        let path = format!("/search?{}", url.query().unwrap_or(""));
        spotify_call(state, reqwest::Method::GET, &path, None)
            .await
            .map(|v| v.map(|v| spotify::map_albums(&v)).unwrap_or_default())
    };
    let strict = search(spotify::search_query(artist, title)).await?;
    if !strict.is_empty() {
        return Ok(strict);
    }
    // Recherche stricte vide (titres approximatifs côté Discogs) : recherche libre.
    Ok(search(format!("{artist} {title}")).await?)
}

/// Lance l'album du disque (ou une de ses pistes) sur l'appareil Spotify actif.
/// Sans album associé, prend la meilleure correspondance et l'enregistre.
#[tauri::command]
pub async fn spotify_play(state: State<'_, AppState>, id: i64, track: Option<u32>) -> Result<Vinyl, String> {
    let mut v = vinyl_or_err(&state, id).await?;
    let album_id = match v.spotify_album_id.clone() {
        Some(a) => a,
        None => {
            let candidates = find_albums(&state, &v.artist, &v.title).await?;
            let best = spotify::best_match(&candidates, &v.artist, &v.title)
                .ok_or_else(|| format!("Aucun album Spotify trouvé pour {} — {}", v.artist, v.title))?;
            let album_id = candidates[best].id.clone();
            v = store_spotify_album(&state, id, Some(album_id.clone())).await?.ok_or("Vinyle introuvable")?;
            album_id
        }
    };
    // Recale la piste sur l'ordre de l'édition Spotify (titres comparés).
    let track = match track {
        Some(i) => {
            let title = v.tracklist.get(i as usize).map(|t| t.title.clone()).unwrap_or_default();
            let names = spotify_call(&state, reqwest::Method::GET, &format!("/albums/{album_id}/tracks?limit=50"), None)
                .await
                .ok()
                .flatten()
                .map(|v| spotify::map_track_names(&v))
                .unwrap_or_default();
            Some(spotify::track_position(&names, &title, i))
        }
        None => None,
    };
    spotify_start(&state, spotify::play_body(&album_id, track)).await?;
    // Historique d'écoute : sans serveur ou hors ligne, on ignore l'erreur.
    if let Ok(Some(remote)) = remote_of(&state) {
        let http = state.http.clone();
        tauri::async_runtime::spawn(async move {
            let _ = remote.record_play(&http, id).await;
        });
    }
    Ok(v)
}

#[tauri::command]
pub fn spotify_liked(state: State<'_, AppState>) -> Result<Vec<spotify::LikedTrack>, String> {
    let liked = state.spotify_liked.lock().map(|l| l.clone()).unwrap_or_default();
    match state.spotify_liked_error.lock().ok().and_then(|e| e.clone()) {
        Some(e) if liked.is_empty() => Err(e),
        _ => Ok(liked),
    }
}

#[tauri::command]
pub async fn spotify_play_uri(state: State<'_, AppState>, uri: String) -> Result<(), String> {
    Ok(spotify_start(&state, serde_json::json!({ "uris": [uri] })).await?)
}

#[tauri::command]
pub async fn spotify_control(state: State<'_, AppState>, action: String) -> Result<(), String> {
    let (method, path) = match action.as_str() {
        "pause" => (reqwest::Method::PUT, "/me/player/pause"),
        "resume" => (reqwest::Method::PUT, "/me/player/play"),
        "next" => (reqwest::Method::POST, "/me/player/next"),
        "previous" => (reqwest::Method::POST, "/me/player/previous"),
        other => return Err(format!("Action Spotify inconnue : {other}")),
    };
    spotify_call(&state, method, path, None).await?;
    Ok(())
}

/// Spotify s'il joue, sinon ce que l'OS annonce (MPRIS / SMTC) ; à défaut, une pause de l'un ou de l'autre.
pub async fn now_playing_any(state: &AppState) -> Option<spotify::NowPlaying> {
    let sp = spotify_now_playing_api(state).await.ok().flatten();
    if sp.as_ref().is_some_and(|n| n.is_playing) {
        return sp;
    }
    let sys = crate::media::now_playing().await;
    if sys.as_ref().is_some_and(|n| n.is_playing) {
        return sys;
    }
    sp.or(sys)
}

async fn spotify_now_playing_api(state: &AppState) -> Result<Option<spotify::NowPlaying>, String> {
    let v = spotify_call(state, reqwest::Method::GET, "/me/player", None).await;
    match v {
        Ok(v) => Ok(v.as_ref().and_then(spotify::map_now_playing)),
        // Rien en cours de lecture : pas une erreur pour l'affichage.
        Err(spotify::ApiError::NoActiveDevice) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

#[tauri::command]
pub async fn spotify_now_playing(state: State<'_, AppState>) -> Result<Option<spotify::NowPlaying>, String> {
    Ok(now_playing_any(&state).await)
}

// ───────────── Potes ─────────────

fn social_remote(state: &AppState) -> Result<Remote, String> {
    remote_of(state)?.ok_or_else(|| "Les potes demandent un serveur Crate".into())
}

#[tauri::command]
pub async fn get_social_status(state: State<'_, AppState>) -> Result<Option<remote::Status>, String> {
    match remote_of(&state)? {
        Some(r) => Ok(Some(r.status(&state.http).await?)),
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn set_social_status(app: AppHandle, state: State<'_, AppState>, incognito: Option<bool>, dnd: Option<bool>) -> Result<remote::Status, String> {
    let r = social_remote(&state)?;
    r.set_status(&state.http, incognito, dnd).await?;
    let status = r.status(&state.http).await?;
    crate::social::apply_status(&app, status);
    Ok(status)
}

#[tauri::command]
pub async fn list_friends(state: State<'_, AppState>) -> Result<Vec<remote::Friend>, String> {
    match remote_of(&state)? {
        Some(r) => r.friends(&state.http).await,
        None => Ok(vec![]),
    }
}

#[tauri::command]
pub async fn get_messages(state: State<'_, AppState>, handle: String, after: Option<i64>) -> Result<Vec<remote::Message>, String> {
    social_remote(&state)?.messages(&state.http, &handle, after).await
}

#[tauri::command]
pub async fn send_message(
    state: State<'_, AppState>,
    handle: String,
    body: Option<String>,
    recommendation: Option<remote::Recommendation>,
) -> Result<remote::Message, String> {
    social_remote(&state)?.send_message(&state.http, &handle, body.as_deref(), recommendation.as_ref()).await
}

// ───────────── Lancement à l'ouverture de session ─────────────

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let launcher = app.autolaunch();
    if enabled { launcher.enable() } else { launcher.disable() }.map_err(|e| e.to_string())
}

// ───────────── Serveur Crate ─────────────

/// Serveur configuré (adresse + jeton) : la collection y vit à la place de la base locale.
pub(crate) fn remote_of(state: &AppState) -> Result<Option<Remote>, String> {
    let cfg = config::load(&state.config_path)?;
    let Some(url) = cfg.server_url.clone() else { return Ok(None) };
    let token = secrets::read(&Keyring, secrets::SERVER_TOKEN, &cfg.server_token)
        .ok_or("Serveur Crate : jeton manquant (palette → « Réglages : serveur Crate »)")?;
    Ok(Some(Remote { url, token }))
}

#[derive(serde::Serialize)]
pub struct ServerStatus {
    pub url: Option<String>,
}

#[tauri::command]
pub fn get_server(state: State<'_, AppState>) -> Result<ServerStatus, String> {
    Ok(ServerStatus { url: config::load(&state.config_path)?.server_url })
}

/// Vérifie l'adresse et le jeton auprès du serveur avant de les enregistrer.
#[tauri::command]
pub async fn set_server(state: State<'_, AppState>, url: String, token: String) -> Result<(), String> {
    let url = remote::normalize_url(&url)?;
    let token = token.trim().to_string();
    if token.is_empty() {
        return Err("Jeton vide".into());
    }
    let r = Remote { url: url.clone(), token: token.clone() };
    r.list(&state.http, &VinylFilters::default()).await?;
    let mut cfg = config::load(&state.config_path)?;
    cfg.server_url = Some(url);
    secrets::write(&Keyring, secrets::SERVER_TOKEN, Some(&token), &mut cfg.server_token);
    config::save(&state.config_path, &cfg)?;
    // Le premier client qui se connecte avec un token Discogs local le partage aux autres.
    *state.discogs_token.lock().map_err(|e| e.to_string())? = None;
    let local = secrets::read(&Keyring, secrets::DISCOGS_TOKEN, &cfg.discogs_token);
    // Partage au mieux : la connexion est déjà enregistrée, un échec ici ne doit pas la faire échouer.
    if let (Some(local), Ok(None)) = (local, r.discogs_token(&state.http).await) {
        let _ = r.set_discogs_token(&state.http, Some(&local)).await;
    }
    Ok(())
}

/// Connexion par le navigateur : le serveur renvoie un jeton sur un port local libre
/// après autorisation, puis on l'enregistre comme `set_server`.
#[tauri::command]
pub async fn remote_connect(app: AppHandle, state: State<'_, AppState>, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let url = remote::normalize_url(&url)?;
    let device = ["COMPUTERNAME", "HOSTNAME"]
        .iter()
        .find_map(|k| std::env::var(k).ok())
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "Crate desktop".into());
    let nonce = spotify::pkce()?.state;
    let (listener, port) = spotify::listen(0)?;
    let mut auth = url::Url::parse(&format!("{url}/connect/desktop")).map_err(|e| e.to_string())?;
    auth.query_pairs_mut()
        .append_pair("redirect_uri", &format!("http://127.0.0.1:{port}/callback"))
        .append_pair("state", &nonce)
        .append_pair("name", &device);
    let expected = nonce.clone();
    let waiter = tauri::async_runtime::spawn_blocking(move || {
        spotify::wait_for_callback(listener, &expected, "token", "Crate est connect\u{e9}. Tu peux fermer cet onglet.")
    });
    app.opener().open_url(auth.as_str(), None::<&str>).map_err(|e| e.to_string())?;
    let token = waiter.await.map_err(|e| e.to_string())??;
    set_server(state, url, token).await
}

/// Revient à la collection locale (celle du serveur n'est pas touchée).
#[tauri::command]
pub fn disconnect_server(state: State<'_, AppState>) -> Result<(), String> {
    let mut cfg = config::load(&state.config_path)?;
    cfg.server_url = None;
    secrets::write(&Keyring, secrets::SERVER_TOKEN, None, &mut cfg.server_token);
    *state.discogs_token.lock().map_err(|e| e.to_string())? = None;
    config::save(&state.config_path, &cfg)
}

/// Envoie au serveur les disques de la base locale qu'il n'a pas encore (pochettes comprises).
#[tauri::command]
pub async fn push_local_to_server(app: AppHandle, state: State<'_, AppState>) -> Result<usize, String> {
    use base64::Engine;
    let r = remote_of(&state)?.ok_or("Aucun serveur Crate configuré")?;
    let on_server: std::collections::HashSet<i64> =
        r.list(&state.http, &VinylFilters::default()).await?.into_iter().map(|v| v.discogs_id).collect();
    let local: Vec<Vinyl> = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::list(&conn, &VinylFilters::default())?
    };
    let todo: Vec<Vinyl> = local.into_iter().filter(|v| !on_server.contains(&v.discogs_id)).collect();
    let total = todo.len();
    let mut sent = 0;
    for (i, v) in todo.into_iter().enumerate() {
        let cover = v
            .cover_path
            .as_deref()
            .and_then(|p| std::fs::read(p).ok())
            .map(|b| base64::engine::general_purpose::STANDARD.encode(b));
        let record = NewVinylRecord {
            discogs_id: v.discogs_id,
            artist: v.artist.clone(),
            title: v.title.clone(),
            year: v.year,
            label: v.label,
            genres: v.genres,
            cover_path: None,
            tracklist: v.tracklist,
            purchase_date: v.purchase_date,
            condition: v.condition,
            notes: v.notes,
        };
        let current = match r.insert(&state.http, &record, None, cover).await {
            Ok(added) => {
                sent += 1;
                if let Some(album) = v.spotify_album_id {
                    let _ = r.set_spotify(&state.http, added.id, Some(album)).await;
                }
                format!("{} — {}", v.artist, v.title)
            }
            Err(e) => format!("{} — {} ignoré : {e}", v.artist, v.title),
        };
        let _ = app.emit("import-progress", ImportProgress { done: i + 1, total, current });
    }
    Ok(sent)
}

/// Thème du compte sur le serveur (None hors connexion au serveur).
#[tauri::command]
pub async fn server_theme(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let Some(remote) = remote_of(&state)? else { return Ok(None) };
    Ok(remote.me(&state.http).await?.map(|p| p.theme))
}

#[tauri::command]
pub async fn set_server_theme(state: State<'_, AppState>, theme: String) -> Result<(), String> {
    match remote_of(&state)? {
        Some(remote) => remote.set_theme(&state.http, &theme).await,
        None => Ok(()),
    }
}

/// Dernières écoutes du compte (vide hors connexion au serveur).
#[tauri::command]
pub async fn recent_plays(state: State<'_, AppState>, limit: u32) -> Result<Vec<serde_json::Value>, String> {
    let Some(remote) = remote_of(&state)? else { return Ok(vec![]) };
    remote.recent_plays(&state.http, limit).await
}

/// `{ count, last_played_at, recent }` pour un disque (None hors connexion au serveur).
#[tauri::command]
pub async fn vinyl_plays(state: State<'_, AppState>, id: i64) -> Result<Option<serde_json::Value>, String> {
    let Some(remote) = remote_of(&state)? else { return Ok(None) };
    remote.vinyl_plays(&state.http, id).await
}

/// Collections du compte (vide hors connexion au serveur : elles n'existent que là-bas).
#[tauri::command]
pub async fn list_collections(state: State<'_, AppState>) -> Result<Vec<CollectionInfo>, String> {
    let Some(remote) = remote_of(&state)? else { return Ok(vec![]) };
    remote.collections(&state.http).await
}

#[tauri::command]
pub async fn create_collection(state: State<'_, AppState>, name: String, kind: String) -> Result<Vec<CollectionInfo>, String> {
    let remote = remote_of(&state)?.ok_or("Les collections demandent un serveur Crate")?;
    remote.create_collection(&state.http, &name, &kind).await
}

#[tauri::command]
pub async fn set_vinyl_collections(state: State<'_, AppState>, id: i64, collection_ids: Vec<i64>) -> Result<Vinyl, String> {
    let remote = remote_of(&state)?.ok_or("Les collections demandent un serveur Crate")?;
    remote.set_collections(&state.http, id, &collection_ids).await?.ok_or_else(|| "Disque introuvable".into())
}

#[cfg(test)]
mod tests {
    use super::valid_spotify_id;

    #[test]
    fn spotify_id_valide() {
        assert!(valid_spotify_id(&"a1".repeat(16)));
        assert!(!valid_spotify_id("trop-court"));
        assert!(!valid_spotify_id(&"zz".repeat(16)));
    }
}
