//! Spotify : OAuth PKCE (sans secret client) + pilotage via Spotify Connect.
//! Le Web Playback SDK exige Widevine, absent de WebKitGTK : Crate commande donc
//! l'appli Spotify déjà ouverte (desktop, téléphone…), ce qui demande Premium.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Le dashboard Spotify refuse une URI loopback sans port (« not secure ») malgré sa doc :
/// port fixe, peu courant pour limiter les conflits.
pub const REDIRECT_PORT: u16 = 43821;
/// URI à déclarer dans le dashboard Spotify.
pub const REGISTERED_REDIRECT_URI: &str = "http://127.0.0.1:43821/callback";

pub fn redirect_uri(port: u16) -> String {
    format!("http://127.0.0.1:{port}/callback")
}
const SCOPES: &str = "user-read-playback-state user-modify-playback-state user-read-currently-playing user-library-read";
const API: &str = "https://api.spotify.com/v1";
const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(180);

pub struct Pkce {
    pub verifier: String,
    pub challenge: String,
    pub state: String,
}

fn random_token(bytes: usize) -> Result<String, String> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).map_err(|e| e.to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

pub fn challenge_for(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

pub fn pkce() -> Result<Pkce, String> {
    let verifier = random_token(48)?;
    Ok(Pkce { challenge: challenge_for(&verifier), verifier, state: random_token(16)? })
}

pub fn authorize_url(client_id: &str, p: &Pkce, redirect_uri: &str) -> String {
    let mut url = url::Url::parse("https://accounts.spotify.com/authorize").expect("URL fixe");
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", &p.challenge)
        .append_pair("state", &p.state)
        .append_pair("scope", SCOPES);
    url.into()
}

/// Extrait le paramètre `key` (`code`, `token`…) de la première ligne HTTP du callback
/// ("GET /callback?code=…&state=… HTTP/1.1").
pub fn parse_callback(request_line: &str, expected_state: &str, key: &str) -> Result<String, String> {
    let target = request_line.split_whitespace().nth(1).ok_or("requête de callback invalide")?;
    let url = url::Url::parse(&format!("http://127.0.0.1{target}")).map_err(|e| e.to_string())?;
    if url.path() != "/callback" {
        return Err(format!("chemin inattendu : {}", url.path()));
    }
    let get = |k: &str| url.query_pairs().find(|(key, _)| key == k).map(|(_, v)| v.into_owned());
    if let Some(err) = get("error") {
        return Err(format!("Connexion refusée : {err}"));
    }
    if get("state").as_deref() != Some(expected_state) {
        return Err("state OAuth invalide (requête inattendue)".into());
    }
    get(key).ok_or_else(|| format!("{key} OAuth absent"))
}

/// Ouvre l'écoute du callback sur `port` (0 = port libre au hasard).
pub fn listen(port: u16) -> Result<(TcpListener, u16), String> {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("Connexion : port {port} déjà utilisé ({e}). Ferme l'appli qui l'occupe puis réessaie."))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok((listener, port))
}

/// Attend la redirection du navigateur (bloquant, à lancer hors du thread async) et renvoie
/// le paramètre `key`. `done` : message affiché dans le navigateur en cas de succès.
pub fn wait_for_callback(listener: TcpListener, state: &str, key: &str, done: &str) -> Result<String, String> {
    let deadline = Instant::now() + LOGIN_TIMEOUT;
    loop {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let line = request.lines().next().unwrap_or("");
                // Le navigateur peut demander /favicon.ico : on l'ignore et on continue d'attendre.
                if !line.contains("/callback") {
                    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                    continue;
                }
                let result = parse_callback(line, state, key);
                let body = match &result {
                    Ok(_) => done,
                    Err(_) => "Connexion \u{e9}chou\u{e9}e. Retourne dans Crate pour le d\u{e9}tail.",
                };
                let html = format!("<!doctype html><meta charset=utf-8><body style=\"font:16px sans-serif;background:#15100c;color:#f3e9da;display:grid;place-items:center;height:100vh;margin:0\">{body}</body>");
                let _ = stream.write_all(
                    format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}", html.len()).as_bytes(),
                );
                return result;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() > deadline {
                    return Err("Connexion abandonnée (pas de réponse du navigateur en 3 min).".into());
                }
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

pub struct Tokens {
    pub access: String,
    pub refresh: Option<String>,
    pub expires_at: Instant,
}

async fn token_request(http: &reqwest::Client, form: &[(&str, &str)]) -> Result<Tokens, String> {
    let resp = http.post(TOKEN_URL).form(form).send().await.map_err(|e| format!("Spotify : {e}"))?;
    let status = resp.status();
    let v: Value = resp.json().await.map_err(|e| format!("Spotify : réponse illisible : {e}"))?;
    if !status.is_success() {
        let msg = v.get("error_description").or(v.get("error")).and_then(|m| m.as_str()).unwrap_or("erreur inconnue");
        return Err(format!("Spotify HTTP {status} : {msg}"));
    }
    let access = v.get("access_token").and_then(|t| t.as_str()).ok_or("Spotify : access_token absent")?;
    let expires = v.get("expires_in").and_then(|t| t.as_u64()).unwrap_or(3600);
    Ok(Tokens {
        access: access.to_string(),
        refresh: v.get("refresh_token").and_then(|t| t.as_str()).map(String::from),
        // Marge d'une minute pour ne pas utiliser un token sur le point d'expirer.
        expires_at: Instant::now() + Duration::from_secs(expires.saturating_sub(60)),
    })
}

pub async fn exchange_code(
    http: &reqwest::Client,
    client_id: &str,
    code: &str,
    verifier: &str,
    redirect_uri: &str,
) -> Result<Tokens, String> {
    token_request(
        http,
        &[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
            ("client_id", client_id),
            ("code_verifier", verifier),
        ],
    )
    .await
}

pub async fn refresh(http: &reqwest::Client, client_id: &str, refresh_token: &str) -> Result<Tokens, String> {
    token_request(http, &[("grant_type", "refresh_token"), ("refresh_token", refresh_token), ("client_id", client_id)]).await
}

pub enum ApiError {
    Unauthorized,
    NoActiveDevice,
    Other(String),
}

impl From<ApiError> for String {
    fn from(e: ApiError) -> Self {
        match e {
            ApiError::Unauthorized => "Session Spotify expirée : reconnecte Spotify depuis la palette.".into(),
            ApiError::NoActiveDevice => "Aucun appareil Spotify actif : ouvre Spotify (ordi ou téléphone) puis réessaie.".into(),
            ApiError::Other(m) => m,
        }
    }
}

/// Appel à l'API Web. Renvoie `None` pour une réponse sans corps (204, commandes de lecture).
pub async fn call(
    http: &reqwest::Client,
    token: &str,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
) -> Result<Option<Value>, ApiError> {
    let mut req = http.request(method, format!("{API}{path}")).bearer_auth(token);
    req = match body {
        Some(b) => req.json(&b),
        // Spotify refuse les PUT/POST sans Content-Length.
        None => req.header(reqwest::header::CONTENT_LENGTH, "0"),
    };
    let resp = req.send().await.map_err(|e| ApiError::Other(format!("Spotify : {e}")))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(ApiError::Unauthorized);
    }
    let v: Option<Value> = serde_json::from_str(&text).ok();
    if !status.is_success() {
        let reason = v.as_ref().and_then(|v| v["error"]["reason"].as_str()).unwrap_or("");
        if status == reqwest::StatusCode::NOT_FOUND && (reason == "NO_ACTIVE_DEVICE" || path.starts_with("/me/player")) {
            return Err(ApiError::NoActiveDevice);
        }
        let msg = v.as_ref().and_then(|v| v["error"]["message"].as_str().map(String::from)).unwrap_or(text);
        return Err(ApiError::Other(format!("Spotify HTTP {status} : {msg}")));
    }
    Ok(v)
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AlbumMatch {
    pub id: String,
    pub name: String,
    pub artist: String,
    pub year: Option<i64>,
    pub image: Option<String>,
    pub total_tracks: i64,
}

pub fn search_query(artist: &str, title: &str) -> String {
    format!("album:{} artist:{}", clean_title(title), artist)
}

pub fn map_albums(v: &Value) -> Vec<AlbumMatch> {
    v["albums"]["items"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|a| {
                    Some(AlbumMatch {
                        id: a["id"].as_str()?.to_string(),
                        name: a["name"].as_str()?.to_string(),
                        artist: a["artists"][0]["name"].as_str().unwrap_or("").to_string(),
                        year: a["release_date"].as_str().and_then(|d| d.get(..4)).and_then(|y| y.parse().ok()),
                        image: a["images"][0]["url"].as_str().map(String::from),
                        total_tracks: a["total_tracks"].as_i64().unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Retire les mentions d'édition ("(Remastered 2009)", "- Deluxe") qui diffèrent entre Discogs et Spotify.
fn clean_title(s: &str) -> String {
    let cut = s.find(" (").or_else(|| s.find(" [")).or_else(|| s.find(" - ")).unwrap_or(s.len());
    s[..cut].trim().to_string()
}

fn norm(s: &str) -> String {
    clean_title(s).to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Meilleur candidat : même titre et même artiste, sinon même titre, sinon le premier résultat.
pub fn best_match(candidates: &[AlbumMatch], artist: &str, title: &str) -> Option<usize> {
    let (a, t) = (norm(artist), norm(title));
    candidates
        .iter()
        .position(|c| norm(&c.name) == t && norm(&c.artist) == a)
        .or_else(|| candidates.iter().position(|c| norm(&c.name) == t))
        .or(if candidates.is_empty() { None } else { Some(0) })
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NowPlaying {
    pub is_playing: bool,
    pub track: String,
    pub artist: String,
    pub album: String,
    pub album_id: Option<String>,
    pub image: Option<String>,
    pub progress_ms: i64,
    pub duration_ms: i64,
    pub device: Option<String>,
    /// "spotify" ou "system" (lecteur détecté via l'OS).
    pub source: String,
}

pub fn map_now_playing(v: &Value) -> Option<NowPlaying> {
    let item = v.get("item").filter(|i| !i.is_null())?;
    Some(NowPlaying {
        is_playing: v["is_playing"].as_bool().unwrap_or(false),
        track: item["name"].as_str().unwrap_or("").to_string(),
        artist: item["artists"][0]["name"].as_str().unwrap_or("").to_string(),
        album: item["album"]["name"].as_str().unwrap_or("").to_string(),
        album_id: item["album"]["id"].as_str().map(String::from),
        image: item["album"]["images"][0]["url"].as_str().map(String::from),
        progress_ms: v["progress_ms"].as_i64().unwrap_or(0),
        duration_ms: item["duration_ms"].as_i64().unwrap_or(0),
        device: v["device"]["name"].as_str().map(String::from),
        source: "spotify".into(),
    })
}

/// Appareil à utiliser quand aucun n'est actif : l'ordinateur de préférence.
pub fn pick_device(v: &Value) -> Option<String> {
    let devices = v["devices"].as_array()?;
    devices
        .iter()
        .find(|d| d["is_active"].as_bool() == Some(true))
        .or_else(|| devices.iter().find(|d| d["type"].as_str() == Some("Computer")))
        .or_else(|| devices.first())
        .and_then(|d| d["id"].as_str().map(String::from))
}

pub fn map_track_names(v: &Value) -> Vec<String> {
    v["items"]
        .as_array()
        .map(|a| a.iter().filter_map(|t| t["name"].as_str().map(String::from)).collect())
        .unwrap_or_default()
}

/// Position Spotify d'une piste Discogs : par titre (les éditions diffèrent souvent :
/// bonus, faces réordonnées), sinon même position que sur le vinyle.
pub fn track_position(spotify_names: &[String], title: &str, fallback: u32) -> u32 {
    let wanted = norm(title);
    spotify_names
        .iter()
        .position(|n| norm(n) == wanted)
        .or_else(|| spotify_names.iter().position(|n| !wanted.is_empty() && norm(n).starts_with(&wanted)))
        .map(|i| i as u32)
        .unwrap_or(fallback)
}

pub fn play_body(album_id: &str, track: Option<u32>) -> Value {
    let mut body = json!({ "context_uri": format!("spotify:album:{album_id}") });
    if let Some(position) = track {
        body["offset"] = json!({ "position": position });
    }
    body
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq)]
pub struct LikedTrack {
    pub uri: String,
    pub title: String,
    pub artist: String,
    pub image: Option<String>,
}

impl LikedTrack {
    pub fn label(&self) -> String {
        format!("{} — {}", self.artist, self.title)
    }
}

/// Titres likés, du plus récent au plus ancien.
pub fn map_saved_tracks(v: &Value) -> Vec<LikedTrack> {
    v["items"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|i| {
                    let t = &i["track"];
                    Some(LikedTrack {
                        uri: t["uri"].as_str()?.to_string(),
                        title: t["name"].as_str()?.to_string(),
                        artist: t["artists"][0]["name"].as_str().unwrap_or("").to_string(),
                        // La plus petite pochette suffit pour une ligne.
                        image: t["album"]["images"].as_array().and_then(|im| im.last()).and_then(|im| im["url"].as_str()).map(String::from),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_matches_rfc7636_example() {
        // Exemple de l'annexe B de la RFC 7636.
        assert_eq!(
            challenge_for("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let p = pkce().unwrap();
        assert!(p.verifier.len() >= 43 && p.verifier.len() <= 128);
        let url = authorize_url("cid", &p, &redirect_uri(REDIRECT_PORT));
        assert!(url.contains("code_challenge_method=S256"));
        // Doit être exactement l'URI déclarée dans le dashboard.
        assert_eq!(redirect_uri(REDIRECT_PORT), REGISTERED_REDIRECT_URI);
    }

    #[test]
    fn callback_parsing() {
        assert_eq!(parse_callback("GET /callback?code=abc&state=xyz HTTP/1.1", "xyz", "code").unwrap(), "abc");
        assert_eq!(parse_callback("GET /callback?token=t%2Fk&state=xyz HTTP/1.1", "xyz", "token").unwrap(), "t/k");
        assert!(parse_callback("GET /callback?token=t&state=xyz HTTP/1.1", "xyz", "code").is_err());
        assert!(parse_callback("GET /callback?code=abc&state=bad HTTP/1.1", "xyz", "code").is_err());
        assert!(parse_callback("GET /callback?error=access_denied&state=xyz HTTP/1.1", "xyz", "token").is_err());
        assert!(parse_callback("GET /other?code=abc&state=xyz HTTP/1.1", "xyz", "code").is_err());
    }

    fn album(id: &str, name: &str, artist: &str) -> AlbumMatch {
        AlbumMatch { id: id.into(), name: name.into(), artist: artist.into(), year: None, image: None, total_tracks: 0 }
    }

    #[test]
    fn best_match_prefers_title_and_artist() {
        let c = vec![
            album("1", "Kind of Blue (Legacy Edition)", "Various"),
            album("2", "Kind Of Blue", "Miles Davis"),
            album("3", "Blue", "Miles Davis"),
        ];
        assert_eq!(best_match(&c, "Miles Davis", "Kind of Blue (Remastered)"), Some(1));
        assert_eq!(best_match(&c[..1], "Miles Davis", "Kind of Blue"), Some(0));
        assert_eq!(best_match(&c[2..], "X", "Nothing alike"), Some(0));
        assert_eq!(best_match(&[], "X", "Y"), None);
        assert_eq!(search_query("Air", "Moon Safari (Deluxe)"), "album:Moon Safari artist:Air");
    }

    #[test]
    fn maps_search_and_now_playing() {
        let v = json!({"albums": {"items": [
            {"id": "a1", "name": "Discovery", "artists": [{"name": "Daft Punk"}], "release_date": "2001-03-12",
             "images": [{"url": "https://i.scdn.co/x.jpg"}], "total_tracks": 14},
            {"name": "sans id"}
        ]}});
        let r = map_albums(&v);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].year, Some(2001));
        assert_eq!(r[0].total_tracks, 14);

        let np = json!({"is_playing": true, "progress_ms": 1000, "device": {"name": "desktop"},
            "item": {"name": "One More Time", "duration_ms": 320000, "artists": [{"name": "Daft Punk"}],
                     "album": {"id": "a1", "name": "Discovery", "images": [{"url": "u"}]}}});
        let p = map_now_playing(&np).unwrap();
        assert_eq!((p.track.as_str(), p.album_id.as_deref(), p.duration_ms), ("One More Time", Some("a1"), 320000));
        assert!(map_now_playing(&json!({"item": null})).is_none());
    }

    #[test]
    fn track_position_by_title_then_fallback() {
        let names: Vec<String> = ["Intro (Bonus)", "So What", "Freddie Freeloader - 2009 Remaster", "Blue in Green"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(track_position(&names, "So What", 0), 1);
        assert_eq!(track_position(&names, "Freddie Freeloader", 1), 2);
        assert_eq!(track_position(&names, "Piste inconnue", 3), 3);
        let v = json!({"items": [{"name": "A"}, {"name": "B"}]});
        assert_eq!(map_track_names(&v), vec!["A".to_string(), "B".to_string()]);
    }

    #[test]
    fn maps_saved_tracks() {
        let v = json!({ "items": [{ "track": { "uri": "spotify:track:1", "name": "So What", "artists": [{ "name": "Miles Davis" }] } }, { "track": null }] });
        let t = map_saved_tracks(&v);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].uri.as_str(), t[0].label(), t[0].image.clone()), ("spotify:track:1", "Miles Davis — So What".to_string(), None));
    }

    #[test]
    fn device_and_play_body() {
        let d = json!({"devices": [{"id": "phone", "type": "Smartphone"}, {"id": "pc", "type": "Computer"}]});
        assert_eq!(pick_device(&d).as_deref(), Some("pc"));
        assert_eq!(play_body("a1", Some(2))["offset"]["position"], 2);
        assert!(play_body("a1", None).get("offset").is_none());
    }
}
