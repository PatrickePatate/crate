use std::path::{Path, PathBuf};

pub fn cover_path_for(covers_dir: &Path, discogs_id: i64) -> PathBuf {
    covers_dir.join(format!("{discogs_id}.jpg"))
}

pub async fn download(http: &reqwest::Client, url: &str, dest: &Path) -> Result<(), String> {
    let resp = http
        .get(url)
        .send()
        .await
        .map_err(|e| format!("pochette: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("pochette: HTTP {}", resp.status()));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(dest, &bytes).map_err(|e| e.to_string())?;
    Ok(())
}
