use crate::models::{DiscogsRelease, DiscogsSearchResult, Track};

const API_BASE: &str = "https://api.discogs.com";

pub struct DiscogsClient {
    http: reqwest::Client,
    token: String,
}

impl DiscogsClient {
    pub fn new(token: &str) -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .user_agent("Crate/0.1 (application perso de collection de vinyles)")
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            http,
            token: token.to_string(),
        })
    }

    async fn get(&self, path: &str, params: &[(&str, String)]) -> Result<serde_json::Value, String> {
        let mut all: Vec<(&str, String)> = params.to_vec();
        all.push(("token", self.token.clone()));
        let resp = self
            .http
            .get(format!("{API_BASE}{path}"))
            .query(&all)
            .send()
            .await
            .map_err(|e| format!("Discogs: requête échouée: {e}"))?;
        let status = resp.status();
        let body = resp.text().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            let msg = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(String::from))
                .unwrap_or(body);
            return Err(format!("Discogs HTTP {status}: {msg}"));
        }
        serde_json::from_str(&body).map_err(|e| format!("Discogs: JSON invalide: {e}"))
    }

    pub async fn search(&self, query: &str) -> Result<Vec<DiscogsSearchResult>, String> {
        let v = self
            .get(
                "/database/search",
                &[
                    ("q", query.to_string()),
                    ("type", "release".to_string()),
                    ("per_page", "20".to_string()),
                ],
            )
            .await?;
        Ok(map_search_results(&v))
    }

    /// Recherche par code-barres (EAN/UPC tapé par une douchette ou à la main).
    pub async fn search_barcode(&self, barcode: &str) -> Result<Vec<DiscogsSearchResult>, String> {
        let v = self
            .get("/database/search", &[("barcode", barcode.to_string()), ("type", "release".to_string())])
            .await?;
        Ok(map_search_results(&v))
    }

    /// Nom d'utilisateur Discogs du propriétaire du token.
    pub async fn username(&self) -> Result<String, String> {
        let v = self.get("/oauth/identity", &[]).await?;
        v["username"].as_str().map(String::from).ok_or_else(|| "Discogs : identité introuvable".into())
    }

    /// Une page de la collection (dossier « All ») : ids de releases et nombre total de pages.
    pub async fn collection_page(&self, username: &str, page: u32) -> Result<(Vec<i64>, u32), String> {
        let v = self
            .get(
                &format!("/users/{username}/collection/folders/0/releases"),
                &[("page", page.to_string()), ("per_page", "100".to_string())],
            )
            .await?;
        Ok(map_collection_page(&v))
    }

    /// Prix suggérés par état (nécessite un compte vendeur) : (bas, médian, devise).
    pub async fn price_suggestions(&self, id: i64) -> Result<Option<(f64, f64, String)>, String> {
        let v = self.get(&format!("/marketplace/price_suggestions/{id}"), &[]).await?;
        Ok(map_price_suggestions(&v))
    }

    /// Repli : le prix le plus bas actuellement en vente : (prix, devise).
    pub async fn lowest_price(&self, id: i64) -> Result<Option<(f64, String)>, String> {
        let v = self.get(&format!("/marketplace/stats/{id}"), &[]).await?;
        Ok(map_lowest_price(&v))
    }

    pub async fn release(&self, id: i64) -> Result<DiscogsRelease, String> {
        let v = self.get(&format!("/releases/{id}"), &[]).await?;
        map_release(&v)
    }
}

// --- Mapping pur (testé avec des fixtures) ---

pub fn map_search_results(v: &serde_json::Value) -> Vec<DiscogsSearchResult> {
    let Some(results) = v.get("results").and_then(|r| r.as_array()) else {
        return vec![];
    };
    results
        .iter()
        .filter_map(|item| {
            let id = item.get("id")?.as_i64()?;
            let title = item.get("title")?.as_str()?.to_string();
            let year = item
                .get("year")
                .and_then(|y| y.as_str())
                .and_then(|s| s.parse().ok())
                .or_else(|| item.get("year").and_then(|y| y.as_i64()));
            let label = item
                .get("label")
                .and_then(|l| l.as_array())
                .and_then(|a| a.first())
                .and_then(|x| x.as_str())
                .map(String::from);
            let thumb = item.get("thumb").and_then(|t| t.as_str()).map(String::from);
            let cover_image = item
                .get("cover_image")
                .and_then(|t| t.as_str())
                .map(String::from);
            let format = item
                .get("format")
                .and_then(|f| f.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            Some(DiscogsSearchResult {
                id,
                title,
                year,
                label,
                thumb,
                cover_image,
                format,
                master_id: item.get("master_id").and_then(|m| m.as_i64()).filter(|m| *m > 0),
            })
        })
        .collect()
}

pub fn map_collection_page(v: &serde_json::Value) -> (Vec<i64>, u32) {
    let ids = v["releases"]
        .as_array()
        .map(|a| a.iter().filter_map(|r| r["id"].as_i64().or_else(|| r["basic_information"]["id"].as_i64())).collect())
        .unwrap_or_default();
    let pages = v["pagination"]["pages"].as_u64().unwrap_or(1).max(1) as u32;
    (ids, pages)
}

/// Les valeurs par état (« Very Good (VG) » → {currency, value}) : on garde le plus bas et le médian.
pub fn map_price_suggestions(v: &serde_json::Value) -> Option<(f64, f64, String)> {
    let mut values: Vec<f64> = v.as_object()?.values().filter_map(|p| p["value"].as_f64()).collect();
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let median = if values.len() % 2 == 1 { values[values.len() / 2] } else { (values[values.len() / 2 - 1] + values[values.len() / 2]) / 2.0 };
    let currency = v.as_object()?.values().find_map(|p| p["currency"].as_str()).unwrap_or("USD").to_string();
    Some((values[0], median, currency))
}

pub fn map_lowest_price(v: &serde_json::Value) -> Option<(f64, String)> {
    let value = v["lowest_price"]["value"].as_f64()?;
    Some((value, v["lowest_price"]["currency"].as_str().unwrap_or("USD").to_string()))
}

pub fn map_release(v: &serde_json::Value) -> Result<DiscogsRelease, String> {
    let id = v
        .get("id")
        .and_then(|x| x.as_i64())
        .ok_or("release Discogs sans id")?;
    let artist = v
        .get("artists")
        .and_then(|a| a.as_array())
        .and_then(|a| a.first())
        .and_then(|a| a.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or("")
        .to_string();
    if artist.is_empty() {
        return Err(format!("release Discogs {id} sans artiste"));
    }
    let title = v
        .get("title")
        .and_then(|t| t.as_str())
        .ok_or(format!("release Discogs {id} sans titre"))?
        .to_string();
    let year = v.get("year").and_then(|y| y.as_i64());
    let label = v
        .get("labels")
        .and_then(|l| l.as_array())
        .and_then(|a| a.first())
        .and_then(|l| l.get("name"))
        .and_then(|n| n.as_str())
        .map(String::from);
    let genres = v
        .get("genres")
        .and_then(|g| g.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let images = v.get("images").and_then(|i| i.as_array());
    let cover_image = images
        .and_then(|imgs| {
            imgs.iter()
                .find(|i| i.get("type").and_then(|t| t.as_str()) == Some("primary"))
                .or_else(|| imgs.first())
        })
        .and_then(|i| i.get("uri").and_then(|u| u.as_str()))
        .map(String::from);
    let tracklist = v
        .get("tracklist")
        .and_then(|t| t.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|t| {
                    Some(Track {
                        position: t.get("position")?.as_str()?.to_string(),
                        title: t.get("title")?.as_str()?.to_string(),
                        duration: t
                            .get("duration")
                            .and_then(|d| d.as_str())
                            .unwrap_or("")
                            .to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(DiscogsRelease {
        id,
        artist,
        title,
        year,
        label,
        genres,
        cover_image,
        tracklist,
        master_id: v.get("master_id").and_then(|m| m.as_i64()).filter(|m| *m > 0),
        country: v.get("country").and_then(|c| c.as_str()).filter(|c| !c.is_empty()).map(String::from),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEARCH_FIXTURE: &str = r#"{
        "results": [
            {
                "id": 123,
                "title": "Miles Davis - Kind of Blue",
                "year": "1959",
                "label": ["Columbia"],
                "thumb": "https://i.discogs.com/thumb.jpg",
                "cover_image": "https://i.discogs.com/cover.jpg",
                "format": ["Vinyl", "LP", "Album"]
            },
            {
                "id": 456,
                "title": "Daft Punk - Random Access Memories",
                "label": ["Columbia"],
                "format": ["Vinyl", "2xLP"]
            }
        ]
    }"#;

    const RELEASE_FIXTURE: &str = r#"{
        "id": 123,
        "artists": [{"name": "Miles Davis"}],
        "title": "Kind of Blue",
        "year": 1959,
        "labels": [{"name": "Columbia", "catno": "CL 1355"}],
        "genres": ["Jazz"],
        "styles": ["Modal"],
        "images": [
            {"type": "secondary", "uri": "https://i.discogs.com/back.jpg"},
            {"type": "primary", "uri": "https://i.discogs.com/front.jpg"}
        ],
        "tracklist": [
            {"position": "A1", "title": "So What", "duration": "9:22"},
            {"position": "A2", "title": "Freddie Freeloader", "duration": "9:46"},
            {"position": "B1", "title": "Blue in Green"}
        ]
    }"#;

    #[test]
    fn collection_page_mapping() {
        let v = serde_json::json!({
            "pagination": {"page": 1, "pages": 3},
            "releases": [{"id": 1}, {"basic_information": {"id": 2}}, {"nope": true}]
        });
        assert_eq!(map_collection_page(&v), (vec![1, 2], 3));
        assert_eq!(map_collection_page(&serde_json::json!({})), (vec![], 1));
    }

    #[test]
    fn price_mapping() {
        let v = serde_json::json!({"Good (G)": {"currency": "EUR", "value": 10.0}, "Mint (M)": {"currency": "EUR", "value": 40.0}, "Very Good (VG)": {"currency": "EUR", "value": 20.0}});
        assert_eq!(map_price_suggestions(&v), Some((10.0, 20.0, "EUR".into())));
        assert_eq!(map_price_suggestions(&serde_json::json!({})), None);
        assert_eq!(map_lowest_price(&serde_json::json!({"lowest_price": {"currency": "USD", "value": 7.5}})), Some((7.5, "USD".into())));
        assert_eq!(map_lowest_price(&serde_json::json!({"lowest_price": null, "num_for_sale": 0})), None);
    }

    #[test]
    fn master_id_is_read_and_zero_means_none() {
        let mut v: serde_json::Value = serde_json::from_str(RELEASE_FIXTURE).unwrap();
        assert_eq!(map_release(&v).unwrap().master_id, None);
        v["master_id"] = serde_json::json!(555);
        v["country"] = serde_json::json!("US");
        let r = map_release(&v).unwrap();
        assert_eq!((r.master_id, r.country.as_deref()), (Some(555), Some("US")));
        v["master_id"] = serde_json::json!(0);
        assert_eq!(map_release(&v).unwrap().master_id, None);
    }

    #[test]
    fn search_mapping() {
        let v: serde_json::Value = serde_json::from_str(SEARCH_FIXTURE).unwrap();
        let r = map_search_results(&v);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].id, 123);
        assert_eq!(r[0].title, "Miles Davis - Kind of Blue");
        assert_eq!(r[0].year, Some(1959));
        assert_eq!(r[0].label.as_deref(), Some("Columbia"));
        assert_eq!(r[0].format, "Vinyl, LP, Album");
        // année absente => None
        assert_eq!(r[1].year, None);
    }

    #[test]
    fn release_mapping_prefers_primary_image() {
        let v: serde_json::Value = serde_json::from_str(RELEASE_FIXTURE).unwrap();
        let r = map_release(&v).unwrap();
        assert_eq!(r.id, 123);
        assert_eq!(r.artist, "Miles Davis");
        assert_eq!(r.title, "Kind of Blue");
        assert_eq!(r.year, Some(1959));
        assert_eq!(r.label.as_deref(), Some("Columbia"));
        assert_eq!(r.genres, vec!["Jazz".to_string()]);
        assert_eq!(r.cover_image.as_deref(), Some("https://i.discogs.com/front.jpg"));
        assert_eq!(r.tracklist.len(), 3);
        assert_eq!(r.tracklist[0].position, "A1");
        assert_eq!(r.tracklist[0].duration, "9:22");
        // durée absente => chaîne vide
        assert_eq!(r.tracklist[2].duration, "");
    }

    #[test]
    fn release_mapping_falls_back_to_first_image_and_rejects_missing_artist() {
        let mut v: serde_json::Value = serde_json::from_str(RELEASE_FIXTURE).unwrap();
        v["images"] = serde_json::json!([{"type": "secondary", "uri": "https://i.discogs.com/only.jpg"}]);
        let r = map_release(&v).unwrap();
        assert_eq!(r.cover_image.as_deref(), Some("https://i.discogs.com/only.jpg"));

        let bad = serde_json::json!({"id": 9, "title": "Sans artiste"});
        assert!(map_release(&bad).is_err());
    }
}
