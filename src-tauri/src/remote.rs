//! Client du serveur Crate auto-hébergé (voir `server/`). Quand il est configuré, la
//! collection vit sur le serveur : ces appels remplacent ceux de la base locale.

use reqwest::{Client, Method};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::models::{CollectionInfo, NewVinylRecord, Vinyl, VinylFilters, VinylUpdate};

pub struct Remote {
    pub url: String,
    pub token: String,
}

/// `https://crate.exemple.fr/` → `https://crate.exemple.fr` ; refuse ce qui n'est pas http(s).
pub fn normalize_url(url: &str) -> Result<String, String> {
    let url = url.trim().trim_end_matches('/');
    let parsed = url::Url::parse(url).map_err(|_| format!("Adresse invalide : {url}"))?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err("L'adresse doit commencer par https:// (ou http:// sur ton réseau local)".into());
    }
    Ok(url.to_string())
}

/// Modes du compte : invisible (pas de présence publiée) et ne pas déranger (pas de messages reçus).
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct Status {
    pub incognito: bool,
    pub dnd: bool,
}

/// Ce que l'on écoute, publié aux potes (`PUT /presence`).
#[derive(Debug, serde::Serialize)]
pub struct Presence {
    pub artist: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Listening {
    pub artist: String,
    pub title: String,
    pub album: Option<String>,
    pub source: String,
    pub at: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Friend {
    pub handle: String,
    pub name: String,
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub dnd: bool,
    #[serde(default)]
    pub unread: i64,
    pub listening: Option<Listening>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Recommendation {
    pub artist: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discogs_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spotify_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Message {
    pub id: i64,
    pub from_me: bool,
    pub body: Option<String>,
    pub recommendation: Option<Recommendation>,
    pub created_at: String,
}

/// `/messages/{handle}` avec le pseudo correctement encodé.
fn messages_path(handle: &str) -> String {
    let mut u = url::Url::parse("http://x").expect("URL fixe");
    u.path_segments_mut().expect("base http").push("messages").push(handle);
    u.path().to_string()
}

/// Réglages du compte sur le serveur.
#[derive(Debug, serde::Deserialize)]
pub struct Profile {
    pub theme: String,
    pub spotify_client_id: Option<String>,
}

impl Remote {
    async fn send<T: DeserializeOwned>(&self, http: &Client, method: Method, path: &str, query: Option<&VinylFilters>, body: Option<Value>) -> Result<Option<T>, String> {
        let mut req = http.request(method, format!("{}/api{path}", self.url)).bearer_auth(&self.token);
        if let Some(q) = query {
            req = req.query(q);
        }
        if let Some(b) = body {
            req = req.json(&b);
        }
        let res = req.send().await.map_err(|e| format!("Serveur Crate injoignable : {e}"))?;
        match res.status().as_u16() {
            401 => Err("Serveur Crate : jeton refusé".into()),
            404 => Ok(None),
            204 => Ok(None),
            403 => Err(res.json::<Value>().await.ok().and_then(|v| v["message"].as_str().map(String::from)).unwrap_or_else(|| "Serveur Crate : action refusée".into())),
            s if s >= 400 => Err(format!("Serveur Crate ({s}) : {}", res.text().await.unwrap_or_default())),
            _ => res.json().await.map(Some).map_err(|e| format!("Serveur Crate : réponse illisible ({e})")),
        }
    }

    pub async fn me(&self, http: &Client) -> Result<Option<Profile>, String> {
        self.send(http, Method::GET, "/me", None, None).await
    }

    pub async fn set_theme(&self, http: &Client, theme: &str) -> Result<(), String> {
        self.send::<Value>(http, Method::PUT, "/me", None, Some(serde_json::json!({ "theme": theme }))).await.map(|_| ())
    }

    /// Token Discogs partagé par tous les clients du compte.
    pub async fn discogs_token(&self, http: &Client) -> Result<Option<String>, String> {
        let v: Option<Value> = self.send(http, Method::GET, "/discogs-token", None, None).await?;
        Ok(v.and_then(|v| v["token"].as_str().map(String::from)))
    }

    pub async fn set_discogs_token(&self, http: &Client, token: Option<&str>) -> Result<(), String> {
        self.send::<Value>(http, Method::PUT, "/discogs-token", None, Some(json!({ "token": token }))).await.map(|_| ())
    }

    pub async fn status(&self, http: &Client) -> Result<Status, String> {
        Ok(self.send(http, Method::GET, "/status", None, None).await?.unwrap_or_default())
    }

    pub async fn set_status(&self, http: &Client, incognito: Option<bool>, dnd: Option<bool>) -> Result<(), String> {
        let mut body = serde_json::Map::new();
        if let Some(v) = incognito {
            body.insert("incognito".into(), v.into());
        }
        if let Some(v) = dnd {
            body.insert("dnd".into(), v.into());
        }
        self.send::<Value>(http, Method::PUT, "/status", None, Some(Value::Object(body))).await.map(|_| ())
    }

    /// `None` : on n'écoute plus rien.
    pub async fn set_presence(&self, http: &Client, p: Option<&Presence>) -> Result<(), String> {
        let body = match p {
            Some(p) => serde_json::to_value(p).map_err(|e| e.to_string())?,
            None => json!({ "playing": null }),
        };
        self.send::<Value>(http, Method::PUT, "/presence", None, Some(body)).await.map(|_| ())
    }

    pub async fn friends(&self, http: &Client) -> Result<Vec<Friend>, String> {
        Ok(self.send(http, Method::GET, "/friends", None, None).await?.unwrap_or_default())
    }

    pub async fn messages(&self, http: &Client, handle: &str, after: Option<i64>) -> Result<Vec<Message>, String> {
        let path = format!("{}?after={}", messages_path(handle), after.unwrap_or(0));
        Ok(self.send(http, Method::GET, &path, None, None).await?.unwrap_or_default())
    }

    pub async fn send_message(&self, http: &Client, handle: &str, body: Option<&str>, recommendation: Option<&Recommendation>) -> Result<Message, String> {
        let payload = json!({ "body": body, "recommendation": recommendation });
        let m: Option<Message> = self.send(http, Method::POST, &messages_path(handle), None, Some(payload)).await?;
        m.ok_or_else(|| "Ce destinataire n'est pas dans tes potes".into())
    }

    /// Les pochettes du serveur sont des chemins relatifs (`/covers/42.jpg`).
    fn absolute(&self, mut v: Vinyl) -> Vinyl {
        if let Some(p) = v.cover_path.as_deref().filter(|p| p.starts_with('/')) {
            v.cover_path = Some(format!("{}{p}", self.url));
        }
        v
    }

    pub async fn list(&self, http: &Client, f: &VinylFilters) -> Result<Vec<Vinyl>, String> {
        let list: Vec<Vinyl> = self.send(http, Method::GET, "/vinyls", Some(f), None).await?.unwrap_or_default();
        Ok(list.into_iter().map(|v| self.absolute(v)).collect())
    }

    pub async fn get(&self, http: &Client, id: i64) -> Result<Option<Vinyl>, String> {
        Ok(self.send(http, Method::GET, &format!("/vinyls/{id}"), None, None).await?.map(|v| self.absolute(v)))
    }

    /// Ajoute un disque ; la pochette est soit une URL Discogs, soit le fichier lui-même.
    pub async fn insert(&self, http: &Client, record: &NewVinylRecord, cover_url: Option<&str>, cover_base64: Option<String>) -> Result<Vinyl, String> {
        let mut body = serde_json::to_value(record).map_err(|e| e.to_string())?;
        body["cover_url"] = json!(cover_url);
        body["cover_base64"] = json!(cover_base64);
        let v: Option<Vinyl> = self.send(http, Method::POST, "/vinyls", None, Some(body)).await?;
        v.map(|v| self.absolute(v)).ok_or_else(|| "Serveur Crate : ajout sans réponse".into())
    }

    pub async fn update(&self, http: &Client, id: i64, u: &VinylUpdate) -> Result<Option<Vinyl>, String> {
        let body = serde_json::to_value(u).map_err(|e| e.to_string())?;
        Ok(self.send(http, Method::PATCH, &format!("/vinyls/{id}"), None, Some(body)).await?.map(|v| self.absolute(v)))
    }

    pub async fn delete(&self, http: &Client, id: i64) -> Result<bool, String> {
        // 204 = supprimé ; 404 = déjà absent.
        let res = http
            .delete(format!("{}/api/vinyls/{id}", self.url))
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|e| format!("Serveur Crate injoignable : {e}"))?;
        match res.status().as_u16() {
            204 => Ok(true),
            404 => Ok(false),
            401 => Err("Serveur Crate : jeton refusé".into()),
            s => Err(format!("Serveur Crate ({s})")),
        }
    }

    pub async fn set_spotify(&self, http: &Client, id: i64, album_id: Option<String>) -> Result<Option<Vinyl>, String> {
        let body = json!({ "album_id": album_id });
        Ok(self.send(http, Method::PUT, &format!("/vinyls/{id}/spotify"), None, Some(body)).await?.map(|v| self.absolute(v)))
    }

    /// Écoute lancée : le serveur l'ajoute à l'historique.
    pub async fn record_play(&self, http: &Client, id: i64) -> Result<(), String> {
        self.send::<Value>(http, Method::POST, &format!("/vinyls/{id}/plays"), None, Some(json!({}))).await.map(|_| ())
    }

    pub async fn recent_plays(&self, http: &Client, limit: u32) -> Result<Vec<Value>, String> {
        Ok(self.send(http, Method::GET, &format!("/plays?limit={limit}"), None, None).await?.unwrap_or_default())
    }

    pub async fn vinyl_plays(&self, http: &Client, id: i64) -> Result<Option<Value>, String> {
        self.send(http, Method::GET, &format!("/vinyls/{id}/plays"), None, None).await
    }

    pub async fn collections(&self, http: &Client) -> Result<Vec<CollectionInfo>, String> {
        Ok(self.send(http, Method::GET, "/collections", None, None).await?.unwrap_or_default())
    }

    /// Crée une collection et renvoie la liste à jour.
    pub async fn create_collection(&self, http: &Client, name: &str, kind: &str) -> Result<Vec<CollectionInfo>, String> {
        Ok(self.send(http, Method::POST, "/collections", None, Some(json!({ "name": name, "kind": kind }))).await?.unwrap_or_default())
    }

    /// Remplace les collections d'un disque.
    pub async fn set_collections(&self, http: &Client, id: i64, ids: &[i64]) -> Result<Option<Vinyl>, String> {
        Ok(self.send(http, Method::PUT, &format!("/vinyls/{id}/collections"), None, Some(json!({ "collection_ids": ids }))).await?.map(|v| self.absolute(v)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_validates_url() {
        assert_eq!(normalize_url(" https://crate.exemple.fr/ ").unwrap(), "https://crate.exemple.fr");
        assert_eq!(normalize_url("http://192.168.1.20:8787").unwrap(), "http://192.168.1.20:8787");
        assert!(normalize_url("crate.exemple.fr").is_err());
        assert!(normalize_url("file:///etc/passwd").is_err());
    }

    #[test]
    fn encodes_handle_in_messages_path() {
        assert_eq!(messages_path("lucie"), "/messages/lucie");
        assert_eq!(messages_path("a/b c"), "/messages/a%2Fb%20c");
    }

    #[test]
    fn makes_cover_paths_absolute() {
        let r = Remote { url: "https://c.fr".into(), token: String::new() };
        let v: Vinyl = serde_json::from_value(json!({
            "id": 1, "discogs_id": 42, "artist": "A", "title": "B", "year": null, "label": null, "genres": [],
            "cover_path": "/covers/42.jpg", "tracklist": [], "spotify_album_id": null, "purchase_date": null,
            "condition": null, "notes": null, "added_at": "x"
        }))
        .unwrap();
        assert_eq!(r.absolute(v).cover_path.as_deref(), Some("https://c.fr/covers/42.jpg"));
    }
}

#[cfg(test)]
mod against_server {
    /// Contre un vrai serveur : `CRATE_TEST_SERVER=http://… CRATE_TEST_TOKEN=… cargo test -- --ignored against_server`.
    #[tokio::test]
    #[ignore]
    async fn round_trip_against_running_server() {
        use super::*;
        let r = Remote { url: std::env::var("CRATE_TEST_SERVER").unwrap(), token: std::env::var("CRATE_TEST_TOKEN").unwrap() };
        let http = Client::new();
        let record = NewVinylRecord {
            discogs_id: 999_001,
            artist: "Test".into(),
            title: "Client".into(),
            year: Some(2000),
            label: None,
            genres: vec!["Jazz".into()],
            cover_path: None,
            tracklist: vec![],
            purchase_date: None,
            condition: None,
            notes: None,
        };
        let v = r.insert(&http, &record, None, None).await.unwrap();
        let f = VinylFilters { search: Some("Client".into()), ..Default::default() };
        assert_eq!(r.list(&http, &f).await.unwrap().len(), 1);
        let u = VinylUpdate { notes: Some("ok".into()), ..Default::default() };
        assert_eq!(r.update(&http, v.id, &u).await.unwrap().unwrap().notes.as_deref(), Some("ok"));
        assert_eq!(r.set_spotify(&http, v.id, Some("abc".into())).await.unwrap().unwrap().spotify_album_id.as_deref(), Some("abc"));
        assert!(r.delete(&http, v.id).await.unwrap());
        assert!(r.get(&http, v.id).await.unwrap().is_none());
        let all = r.list(&http, &VinylFilters::default()).await.unwrap();
        assert!(all.iter().all(|v| v.cover_path.as_deref().is_none_or(|p| p.starts_with("http"))));
        let bad = Remote { url: r.url.clone(), token: "faux".into() };
        assert!(bad.list(&http, &VinylFilters::default()).await.unwrap_err().contains("jeton refusé"));
    }
}
