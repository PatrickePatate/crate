use std::path::PathBuf;

/// Covers are shared between accounts: they're keyed by Discogs release...
pub fn path(discogs_id: i64) -> PathBuf {
    let dir = std::env::var("CRATE_COVERS").unwrap_or_else(|_| "storage/app/covers".into());
    PathBuf::from(dir).join(format!("{discogs_id}.jpg"))
}

/// Only Discogs images are fetched: the server never downloads arbitrary URLs...
pub fn is_allowed_url(url: &str) -> bool {
    url.starts_with("https://i.discogs.com/")
}

pub async fn download(url: &str, discogs_id: i64) -> Result<(), String> {
    let response = reqwest::get(url).await.map_err(|e| format!("cover: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("cover: HTTP {}", response.status()));
    }
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    write(discogs_id, &bytes).await
}

pub async fn write(discogs_id: i64, bytes: &[u8]) -> Result<(), String> {
    let dest = path(discogs_id);
    if let Some(dir) = dest.parent() {
        tokio::fs::create_dir_all(dir).await.map_err(|e| e.to_string())?;
    }
    tokio::fs::write(dest, bytes).await.map_err(|e| e.to_string())
}
