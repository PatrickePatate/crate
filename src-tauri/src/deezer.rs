//! Deezer : OAuth classique (app id + secret, pas de PKCE) pour lier le compte, et recherche
//! d'albums via l'API publique. Deezer n'a pas d'API de lecture à distance (type Spotify Connect) :
//! Crate ouvre donc l'album dans l'appli ou le site Deezer au lieu de le piloter.

use serde::Serialize;
use serde_json::Value;

/// Port fixe, distinct de celui de Spotify (43821).
pub const REDIRECT_PORT: u16 = 43822;
/// URI à déclarer dans « Redirect URL after authentication » de l'app Deezer.
pub const REGISTERED_REDIRECT_URI: &str = "http://127.0.0.1:43822/callback";
const API: &str = "https://api.deezer.com";

pub fn redirect_uri(port: u16) -> String {
    format!("http://127.0.0.1:{port}/callback")
}

pub fn authorize_url(app_id: &str, redirect_uri: &str, state: &str) -> String {
    let mut url = url::Url::parse("https://connect.deezer.com/oauth/auth.php").expect("URL fixe");
    url.query_pairs_mut()
        .append_pair("app_id", app_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("perms", "basic_access,offline_access")
        .append_pair("state", state);
    url.into()
}

pub fn token_url(app_id: &str, secret: &str, code: &str) -> String {
    let mut url = url::Url::parse("https://connect.deezer.com/oauth/access_token.php").expect("URL fixe");
    url.query_pairs_mut()
        .append_pair("app_id", app_id)
        .append_pair("secret", secret)
        .append_pair("code", code)
        .append_pair("output", "json");
    url.into()
}

/// Avec `offline_access` le token n'expire pas : pas de refresh à gérer.
pub async fn exchange_code(http: &reqwest::Client, app_id: &str, secret: &str, code: &str) -> Result<String, String> {
    let resp = http.get(token_url(app_id, secret, code)).send().await.map_err(|e| format!("Deezer : {e}"))?;
    let text = resp.text().await.map_err(|e| format!("Deezer : {e}"))?;
    parse_token(&text)
}

/// Deezer répond en JSON (`output=json`), ou en `access_token=…&expires=0` selon les cas.
pub fn parse_token(body: &str) -> Result<String, String> {
    if let Ok(v) = serde_json::from_str::<Value>(body) {
        return v["access_token"].as_str().map(String::from).ok_or_else(|| format!("Deezer : {}", v["error"]["message"].as_str().unwrap_or("jeton absent")));
    }
    url::form_urlencoded::parse(body.as_bytes())
        .find(|(k, _)| k == "access_token")
        .map(|(_, v)| v.into_owned())
        .ok_or_else(|| "Deezer : réponse illisible (app id ou secret incorrect ?)".into())
}

pub fn search_url(artist: &str, title: &str) -> String {
    let mut url = url::Url::parse(&format!("{API}/search/album")).expect("URL fixe");
    url.query_pairs_mut().append_pair("q", &format!("artist:\"{artist}\" album:\"{title}\"")).append_pair("limit", "10");
    url.into()
}

pub fn album_url(id: &str) -> String {
    format!("https://www.deezer.com/album/{id}")
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AlbumMatch {
    pub id: String,
    pub name: String,
    pub artist: String,
    pub image: Option<String>,
    pub total_tracks: i64,
}

pub fn map_albums(v: &Value) -> Vec<AlbumMatch> {
    v["data"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|a| {
                    Some(AlbumMatch {
                        id: a["id"].as_i64()?.to_string(),
                        name: a["title"].as_str()?.to_string(),
                        artist: a["artist"]["name"].as_str().unwrap_or("").to_string(),
                        image: a["cover_medium"].as_str().map(String::from),
                        total_tracks: a["nb_tracks"].as_i64().unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub async fn find_albums(http: &reqwest::Client, artist: &str, title: &str) -> Result<Vec<AlbumMatch>, String> {
    let get = |url: String| async move {
        let v: Value = http.get(url).send().await.map_err(|e| format!("Deezer : {e}"))?.json().await.map_err(|e| format!("Deezer : {e}"))?;
        Ok::<_, String>(map_albums(&v))
    };
    let strict = get(search_url(artist, title)).await?;
    if !strict.is_empty() {
        return Ok(strict);
    }
    // Recherche stricte vide (titres approximatifs côté Discogs) : recherche libre.
    let mut url = url::Url::parse(&format!("{API}/search/album")).expect("URL fixe");
    url.query_pairs_mut().append_pair("q", &format!("{artist} {title}")).append_pair("limit", "10");
    get(url.into()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls() {
        let u = authorize_url("123", REGISTERED_REDIRECT_URI, "st");
        assert!(u.starts_with("https://connect.deezer.com/oauth/auth.php?app_id=123&redirect_uri=http%3A%2F%2F127.0.0.1%3A43822%2Fcallback"));
        assert!(u.contains("perms=basic_access%2Coffline_access") && u.contains("state=st"));
        assert_eq!(token_url("1", "s", "c"), "https://connect.deezer.com/oauth/access_token.php?app_id=1&secret=s&code=c&output=json");
        assert_eq!(album_url("42"), "https://www.deezer.com/album/42");
    }

    #[test]
    fn jeton_et_albums() {
        assert_eq!(parse_token(r#"{"access_token":"tok","expires":0}"#).unwrap(), "tok");
        assert_eq!(parse_token("access_token=tok2&expires=0").unwrap(), "tok2");
        assert!(parse_token("wrong code").is_err());
        let v = serde_json::json!({"data":[{"id":7,"title":"A","artist":{"name":"B"},"cover_medium":"u","nb_tracks":9},{"title":"sans id"}]});
        assert_eq!(map_albums(&v), vec![AlbumMatch { id: "7".into(), name: "A".into(), artist: "B".into(), image: Some("u".into()), total_tracks: 9 }]);
    }
}
