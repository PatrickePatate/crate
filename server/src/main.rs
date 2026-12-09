//! Serveur auto-hébergé de Crate : garde la collection (SQLite + pochettes) et la sert
//! aux apps Crate de bureau (API) et à n'importe quel navigateur (page web).
//!
//! Variables d'environnement :
//! - `CRATE_TOKEN` (obligatoire, 16 caractères min.) : jeton d'accès à l'API ;
//! - `CRATE_DATA` (défaut `./data`) : dossier de la base et des pochettes ;
//! - `CRATE_ADDR` (défaut `0.0.0.0:8787`) : adresse d'écoute ;
//! - `DISCOGS_TOKEN` (facultatif) : active le scan de code-barres et l'ajout depuis la page web.
//!
//! Pas de TLS ici : le mettre derrière un reverse proxy HTTPS (Caddy, nginx…).

#[allow(dead_code)]
#[path = "../../src-tauri/src/models.rs"]
mod models;
#[allow(dead_code)]
#[path = "../../src-tauri/src/db.rs"]
mod db;
#[path = "../../src-tauri/src/covers.rs"]
mod covers;
#[allow(dead_code)]
#[path = "../../src-tauri/src/discogs.rs"]
mod discogs;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{DefaultBodyLimit, Json, Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use base64::Engine;
use rusqlite::Connection;
use serde::Deserialize;

use models::{DiscogsRelease, DiscogsSearchResult, NewVinylRecord, Vinyl, VinylFilters, VinylUpdate};

struct App {
    db: Mutex<Connection>,
    covers: PathBuf,
    token: String,
    http: reqwest::Client,
    discogs: Option<discogs::DiscogsClient>,
}

type Shared = Arc<App>;
type ApiResult<T> = Result<T, (StatusCode, String)>;

fn internal(e: String) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e)
}

#[tokio::main]
async fn main() -> Result<(), String> {
    let token = std::env::var("CRATE_TOKEN").unwrap_or_default();
    if token.len() < 16 {
        return Err("CRATE_TOKEN manquant ou trop court (16 caractères min.)".into());
    }
    let data = PathBuf::from(std::env::var("CRATE_DATA").unwrap_or_else(|_| "data".into()));
    let covers = data.join("covers");
    std::fs::create_dir_all(&covers).map_err(|e| format!("{}: {e}", covers.display()))?;
    let app = Arc::new(App {
        db: Mutex::new(db::init(&data.join("crate.db"))?),
        covers,
        token,
        http: reqwest::Client::new(),
        discogs: match std::env::var("DISCOGS_TOKEN").ok().filter(|t| !t.trim().is_empty()) {
            Some(t) => Some(discogs::DiscogsClient::new(&t)?),
            None => None,
        },
    });
    let addr = std::env::var("CRATE_ADDR").unwrap_or_else(|_| "0.0.0.0:8787".into());
    let listener = tokio::net::TcpListener::bind(&addr).await.map_err(|e| format!("{addr}: {e}"))?;
    println!("Crate server sur http://{addr} (données : {})", data.display());
    axum::serve(listener, router(app)).await.map_err(|e| e.to_string())
}

fn router(app: Shared) -> Router {
    let api = Router::new()
        .route("/vinyls", get(list).post(create))
        .route("/vinyls/{id}", get(read).patch(update).delete(remove))
        .route("/vinyls/{id}/spotify", axum::routing::put(set_spotify))
        .route("/discogs/barcode/{code}", get(barcode))
        .route("/discogs/releases/{id}", get(release).post(add_release))
        .layer(middleware::from_fn_with_state(app.clone(), auth))
        // Une pochette envoyée en base64 dépasse vite la limite par défaut (2 Mo).
        .layer(DefaultBodyLimit::max(16 * 1024 * 1024));
    Router::new()
        .route("/", get(|| async { Html(include_str!("web.html")) }))
        .route("/covers/{file}", get(cover))
        .nest("/api", api)
        .with_state(app)
}

/// `Authorization: Bearer <CRATE_TOKEN>`, comparé en temps constant.
async fn auth(State(app): State<Shared>, headers: HeaderMap, req: Request, next: Next) -> Response {
    let given = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    if !same(given.as_bytes(), app.token.as_bytes()) {
        return (StatusCode::UNAUTHORIZED, "jeton invalide").into_response();
    }
    next.run(req).await
}

fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Le chemin local de la pochette devient une URL relative au serveur.
fn public(mut v: Vinyl) -> Vinyl {
    if v.cover_path.is_some() {
        v.cover_path = Some(format!("/covers/{}.jpg", v.discogs_id));
    }
    v
}

async fn list(State(app): State<Shared>, Query(f): Query<VinylFilters>) -> ApiResult<Json<Vec<Vinyl>>> {
    let conn = app.db.lock().unwrap();
    Ok(Json(db::list(&conn, &f).map_err(internal)?.into_iter().map(public).collect()))
}

async fn read(State(app): State<Shared>, Path(id): Path<i64>) -> ApiResult<Json<Vinyl>> {
    let conn = app.db.lock().unwrap();
    db::get(&conn, id).map_err(internal)?.map(|v| Json(public(v))).ok_or((StatusCode::NOT_FOUND, "introuvable".into()))
}

#[derive(Deserialize)]
struct NewRemoteVinyl {
    #[serde(flatten)]
    record: NewVinylRecord,
    /// Pochette Discogs à télécharger (seul i.discogs.com est accepté).
    cover_url: Option<String>,
    /// Ou la pochette elle-même (envoi d'une collection locale existante).
    cover_base64: Option<String>,
}

/// N'accepte que les images Discogs : le serveur ne va pas chercher n'importe quelle URL.
fn allowed_cover_url(url: &str) -> bool {
    url.starts_with("https://i.discogs.com/")
}

async fn create(State(app): State<Shared>, Json(body): Json<NewRemoteVinyl>) -> ApiResult<(StatusCode, Json<Vinyl>)> {
    store(&app, body.record, body.cover_url, body.cover_base64).await
}

/// Enregistre un disque et sa pochette (fichier envoyé, ou URL Discogs téléchargée).
async fn store(app: &App, mut record: NewVinylRecord, cover_url: Option<String>, cover_base64: Option<String>) -> ApiResult<(StatusCode, Json<Vinyl>)> {
    let dest = covers::cover_path_for(&app.covers, record.discogs_id);
    let stored = if let Some(b64) = cover_base64 {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("pochette base64 : {e}")))?;
        std::fs::write(&dest, bytes).map_err(|e| internal(e.to_string()))?;
        true
    } else if let Some(url) = cover_url {
        if !allowed_cover_url(&url) {
            return Err((StatusCode::BAD_REQUEST, "pochette : seules les images i.discogs.com sont acceptées".into()));
        }
        // Un échec de pochette ne bloque pas l'ajout.
        covers::download(&app.http, &url, &dest).await.map_err(|e| eprintln!("{e}")).is_ok()
    } else {
        false
    };
    record.cover_path = stored.then(|| dest.to_string_lossy().into_owned());
    let conn = app.db.lock().unwrap();
    let v = db::insert(&conn, &record).map_err(|e| {
        if e.contains("UNIQUE") { (StatusCode::CONFLICT, "déjà dans la collection".into()) } else { internal(e) }
    })?;
    Ok((StatusCode::CREATED, Json(public(v))))
}

async fn update(State(app): State<Shared>, Path(id): Path<i64>, Json(u): Json<VinylUpdate>) -> ApiResult<Json<Vinyl>> {
    let conn = app.db.lock().unwrap();
    db::update(&conn, id, &u).map_err(internal)?.map(|v| Json(public(v))).ok_or((StatusCode::NOT_FOUND, "introuvable".into()))
}

async fn remove(State(app): State<Shared>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    let conn = app.db.lock().unwrap();
    let existing = db::get(&conn, id).map_err(internal)?;
    if !db::delete(&conn, id).map_err(internal)? {
        return Err((StatusCode::NOT_FOUND, "introuvable".into()));
    }
    if let Some(path) = existing.and_then(|v| v.cover_path) {
        let _ = std::fs::remove_file(path);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct SpotifyBody {
    album_id: Option<String>,
}

async fn set_spotify(State(app): State<Shared>, Path(id): Path<i64>, Json(b): Json<SpotifyBody>) -> ApiResult<Json<Vinyl>> {
    let conn = app.db.lock().unwrap();
    db::set_spotify_album(&conn, id, b.album_id)
        .map_err(internal)?
        .map(|v| Json(public(v)))
        .ok_or((StatusCode::NOT_FOUND, "introuvable".into()))
}

/// Pochettes publiques : une balise <img> ne peut pas envoyer de jeton.
/// Seuls des noms `<discogs_id>.jpg` sont servis (pas de traversée de dossier).
async fn cover(State(app): State<Shared>, Path(file): Path<String>) -> Response {
    let valid = file.strip_suffix(".jpg").is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()));
    if !valid {
        return StatusCode::NOT_FOUND.into_response();
    }
    match tokio::fs::read(app.covers.join(&file)).await {
        Ok(bytes) => ([(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "public, max-age=86400")], bytes).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    fn app() -> (Router, PathBuf) {
        let dir = std::env::temp_dir().join(format!("crate-server-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("covers")).unwrap();
        let conn = Connection::open_in_memory().unwrap();
        db::apply_schema(&conn).unwrap();
        let app = Arc::new(App { db: Mutex::new(conn), covers: dir.join("covers"), token: "x".repeat(20), http: reqwest::Client::new(), discogs: None });
        (router(app), dir)
    }

    async fn call(r: &Router, method: &str, uri: &str, token: Option<&str>, body: Option<serde_json::Value>) -> (StatusCode, String) {
        use tower::ServiceExt;
        let mut req = axum::http::Request::builder().method(method).uri(uri);
        if let Some(t) = token {
            req = req.header("authorization", format!("Bearer {t}"));
        }
        let req = match body {
            Some(b) => req.header("content-type", "application/json").body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = r.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn api_requires_token_and_round_trips() {
        let (r, _dir) = app();
        let tok = "x".repeat(20);
        assert_eq!(call(&r, "GET", "/api/vinyls", None, None).await.0, StatusCode::UNAUTHORIZED);
        assert_eq!(call(&r, "GET", "/api/vinyls", Some("mauvais"), None).await.0, StatusCode::UNAUTHORIZED);

        let rec = serde_json::json!({
            "discogs_id": 42, "artist": "Miles Davis", "title": "Kind of Blue", "year": 1959,
            "label": "Columbia", "genres": ["Jazz"], "cover_path": null, "tracklist": [],
            "purchase_date": null, "condition": null, "notes": null,
            "cover_base64": "AAEC"
        });
        let (s, body) = call(&r, "POST", "/api/vinyls", Some(&tok), Some(rec.clone())).await;
        assert_eq!(s, StatusCode::CREATED, "{body}");
        let v: Vinyl = serde_json::from_str(&body).unwrap();
        assert_eq!(v.cover_path.as_deref(), Some("/covers/42.jpg"));
        assert_eq!(call(&r, "POST", "/api/vinyls", Some(&tok), Some(rec)).await.0, StatusCode::CONFLICT);

        let (s, body) = call(&r, "GET", "/api/vinyls?search=blue", Some(&tok), None).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(serde_json::from_str::<Vec<Vinyl>>(&body).unwrap().len(), 1);

        let (s, body) = call(&r, "PATCH", &format!("/api/vinyls/{}", v.id), Some(&tok), Some(serde_json::json!({"notes": "Pressage 1959"}))).await;
        assert_eq!(s, StatusCode::OK);
        assert!(body.contains("Pressage 1959"));

        assert_eq!(call(&r, "GET", "/covers/42.jpg", None, None).await.0, StatusCode::OK);
        assert_eq!(call(&r, "GET", "/covers/..%2Fcrate.db", None, None).await.0, StatusCode::NOT_FOUND);

        assert_eq!(call(&r, "DELETE", &format!("/api/vinyls/{}", v.id), Some(&tok), None).await.0, StatusCode::NO_CONTENT);
        assert_eq!(call(&r, "GET", "/covers/42.jpg", None, None).await.0, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn barcode_checks_input_and_discogs_token() {
        let (r, _dir) = app();
        let tok = "x".repeat(20);
        assert_eq!(call(&r, "GET", "/api/discogs/barcode/abc", Some(&tok), None).await.0, StatusCode::BAD_REQUEST);
        assert_eq!(call(&r, "GET", "/api/discogs/barcode/0602547288219", Some(&tok), None).await.0, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(call(&r, "GET", "/api/discogs/barcode/0602547288219", None, None).await.0, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn refuses_non_discogs_cover_urls() {
        let (r, _dir) = app();
        let rec = serde_json::json!({
            "discogs_id": 7, "artist": "A", "title": "B", "year": null, "label": null, "genres": [],
            "cover_path": null, "tracklist": [], "purchase_date": null, "condition": null, "notes": null,
            "cover_url": "http://169.254.169.254/latest"
        });
        assert_eq!(call(&r, "POST", "/api/vinyls", Some(&"x".repeat(20)), Some(rec)).await.0, StatusCode::BAD_REQUEST);
    }
}

// ───────────── Discogs (scan depuis la page web) ─────────────

fn discogs_client(app: &App) -> ApiResult<&discogs::DiscogsClient> {
    app.discogs
        .as_ref()
        .ok_or((StatusCode::SERVICE_UNAVAILABLE, "DISCOGS_TOKEN n'est pas configuré sur le serveur".into()))
}

fn bad_gateway(e: String) -> (StatusCode, String) {
    (StatusCode::BAD_GATEWAY, format!("Discogs : {e}"))
}

async fn barcode(State(app): State<Shared>, Path(code): Path<String>) -> ApiResult<Json<Vec<DiscogsSearchResult>>> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if !(8..=14).contains(&code.len()) || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err((StatusCode::BAD_REQUEST, "code-barres : 8 à 14 chiffres".into()));
    }
    Ok(Json(discogs_client(&app)?.search_barcode(&code).await.map_err(bad_gateway)?))
}

/// Fiche d'un pressage, pour la consulter avant de l'ajouter.
async fn release(State(app): State<Shared>, Path(id): Path<i64>) -> ApiResult<Json<DiscogsRelease>> {
    Ok(Json(discogs_client(&app)?.release(id).await.map_err(bad_gateway)?))
}

async fn add_release(State(app): State<Shared>, Path(id): Path<i64>) -> ApiResult<(StatusCode, Json<Vinyl>)> {
    let rel = discogs_client(&app)?.release(id).await.map_err(bad_gateway)?;
    let record = NewVinylRecord {
        discogs_id: rel.id,
        artist: rel.artist,
        title: rel.title,
        year: rel.year,
        label: rel.label,
        genres: rel.genres,
        cover_path: None,
        tracklist: rel.tracklist,
        purchase_date: None,
        condition: None,
        notes: None,
    };
    store(&app, record, rel.cover_image, None).await
}
