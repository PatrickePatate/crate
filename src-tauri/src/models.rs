use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    #[serde(deserialize_with = "null_as_empty")]
    pub position: String,
    #[serde(deserialize_with = "null_as_empty")]
    pub title: String,
    #[serde(deserialize_with = "null_as_empty")]
    pub duration: String,
}

/// Le serveur change les chaînes vides d'une requête en null (pistes Discogs sans durée).
fn null_as_empty<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vinyl {
    pub id: i64,
    pub discogs_id: i64,
    pub artist: String,
    pub title: String,
    pub year: Option<i64>,
    pub label: Option<String>,
    pub genres: Vec<String>,
    pub cover_path: Option<String>,
    pub tracklist: Vec<Track>,
    pub spotify_album_id: Option<String>,
    pub purchase_date: Option<String>,
    pub condition: Option<String>,
    pub notes: Option<String>,
    pub added_at: String,
    /// Collections du serveur qui contiennent ce disque (vide hors connexion).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub collection_ids: Vec<i64>,
}

/// Une collection du serveur : bac physique ou liste.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionInfo {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub is_favorites: bool,
    pub count: usize,
}

/// Enregistrement complet inséré en base (données Discogs + champs perso).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewVinylRecord {
    pub discogs_id: i64,
    pub artist: String,
    pub title: String,
    pub year: Option<i64>,
    pub label: Option<String>,
    pub genres: Vec<String>,
    pub cover_path: Option<String>,
    pub tracklist: Vec<Track>,
    pub purchase_date: Option<String>,
    pub condition: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortKey {
    Artist,
    Year,
    AddedAt,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct VinylFilters {
    pub search: Option<String>,
    pub artist: Option<String>,
    pub decade: Option<i64>,
    pub genre: Option<String>,
    pub sort: Option<SortKey>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewVinyl {
    pub discogs_id: i64,
    pub purchase_date: Option<String>,
    pub condition: Option<String>,
    pub notes: Option<String>,
}

/// Mise à jour partielle : un champ absent n'est pas modifié ;
/// une chaîne vide efface le champ (NULL en base).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct VinylUpdate {
    pub artist: Option<String>,
    pub title: Option<String>,
    pub year: Option<i64>,
    pub label: Option<String>,
    pub purchase_date: Option<String>,
    pub condition: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscogsSearchResult {
    pub id: i64,
    pub title: String,
    pub year: Option<i64>,
    pub label: Option<String>,
    pub thumb: Option<String>,
    pub cover_image: Option<String>,
    pub format: String,
    #[serde(default)]
    pub master_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscogsRelease {
    pub id: i64,
    pub artist: String,
    pub title: String,
    pub year: Option<i64>,
    pub label: Option<String>,
    pub genres: Vec<String>,
    pub cover_image: Option<String>,
    pub tracklist: Vec<Track>,
    #[serde(default)]
    pub master_id: Option<i64>,
    #[serde(default)]
    pub country: Option<String>,
}
