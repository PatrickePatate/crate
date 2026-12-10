use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::Manager;

/// Secrets locaux, jamais versionnés. Éditables depuis l'app (palette → Réglages).
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AppConfig {
    pub discogs_token: Option<String>,
    pub spotify_client_id: Option<String>,
    /// Dernier id partagé par le serveur (repli hors ligne).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spotify_shared_client_id: Option<String>,
    pub spotify_refresh_token: Option<String>,
    /// Deezer : uniquement perso (app id + secret). Pas de partage serveur : le secret est requis
    /// (pas de PKCE) et ne doit jamais transiter par le serveur.
    pub deezer_app_id: Option<String>,
    /// Replis si le trousseau est indisponible.
    pub deezer_secret: Option<String>,
    pub deezer_token: Option<String>,
    /// Raccourci global, format Tauri (ex. "Super+Alt+V").
    pub shortcut: Option<String>,
    /// Serveur Crate auto-hébergé ; absent = collection locale.
    pub server_url: Option<String>,
    /// Repli si le trousseau est indisponible (sinon le jeton est dans le trousseau).
    pub server_token: Option<String>,
}

/// Ordre de recherche : `config.local.json` à la racine du projet (dev),
/// puis dossier de config de l'app (build packagé).
pub fn resolve_config_path(app: &tauri::AppHandle) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let candidates = [
        cwd.join("config.local.json"),
        cwd.parent().map(|p| p.join("config.local.json")).unwrap_or_default(),
        app.path()
            .app_config_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("crate")
            .join("config.json"),
    ];
    let fallback = candidates[2].clone();
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .unwrap_or(fallback)
}

/// Fichier absent = config vide : l'utilisateur la remplit depuis l'app.
pub fn load(path: &Path) -> Result<AppConfig, String> {
    if !path.is_file() {
        return Ok(AppConfig::default());
    }
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map_err(|e| format!("Config invalide ({}) : {}", path.display(), e))
}

pub fn save(path: &Path, cfg: &AppConfig) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| format!("Écriture config ({}) : {}", path.display(), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_then_load_keeps_other_fields_and_missing_file_is_empty() {
        let path = std::env::temp_dir().join(format!("crate-cfg-{}", std::process::id())).join("config.json");
        assert!(load(&path).unwrap().discogs_token.is_none());
        let cfg = AppConfig { discogs_token: Some("abc".into()), spotify_client_id: Some("sp".into()), ..Default::default() };
        save(&path, &cfg).unwrap();
        let back = load(&path).unwrap();
        assert_eq!(back.discogs_token.as_deref(), Some("abc"));
        assert_eq!(back.spotify_client_id.as_deref(), Some("sp"));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
