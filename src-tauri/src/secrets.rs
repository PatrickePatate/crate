//! Secrets (token Discogs, refresh token Spotify) dans le trousseau du système :
//! Secret Service (GNOME Keyring, KWallet), Keychain macOS, Credential Manager Windows.
//! Si aucun trousseau n'est disponible, ils restent dans le fichier de config, comme avant.

pub const DISCOGS_TOKEN: &str = "discogs_token";
pub const SPOTIFY_REFRESH: &str = "spotify_refresh_token";
pub const DEEZER_SECRET: &str = "deezer_secret";
pub const DEEZER_TOKEN: &str = "deezer_token";
pub const SERVER_TOKEN: &str = "server_token";
const SERVICE: &str = "com.lucien.crate";

pub trait Store {
    fn get(&self, key: &str) -> Result<Option<String>, String>;
    fn set(&self, key: &str, value: &str) -> Result<(), String>;
    fn delete(&self, key: &str) -> Result<(), String>;
}

pub struct Keyring;

impl Store for Keyring {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        let entry = keyring::Entry::new(SERVICE, key).map_err(|e| e.to_string())?;
        match entry.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }
    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        keyring::Entry::new(SERVICE, key)
            .and_then(|e| e.set_password(value))
            .map_err(|e| e.to_string())
    }
    fn delete(&self, key: &str) -> Result<(), String> {
        match keyring::Entry::new(SERVICE, key).and_then(|e| e.delete_credential()) {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// Trousseau d'abord ; sinon la valeur restée en clair dans la config (pas de trousseau, ou pas encore migrée).
pub fn read(store: &impl Store, key: &str, config_field: &Option<String>) -> Option<String> {
    store
        .get(key)
        .ok()
        .flatten()
        .or_else(|| config_field.clone())
        .filter(|v| !v.trim().is_empty())
}

/// Enregistre (ou efface avec `None`) un secret. Le champ de config n'est rempli qu'en
/// repli, quand le trousseau refuse : le secret n'est jamais perdu.
pub fn write(store: &impl Store, key: &str, value: Option<&str>, config_field: &mut Option<String>) {
    match value {
        Some(v) => match store.set(key, v) {
            Ok(()) => *config_field = None,
            Err(e) => {
                eprintln!("trousseau indisponible ({e}) : {key} reste dans la config");
                *config_field = Some(v.to_string());
            }
        },
        None => {
            let _ = store.delete(key);
            *config_field = None;
        }
    }
}

/// Déplace un secret encore en clair dans la config vers le trousseau. Renvoie true si la config a changé.
pub fn migrate(store: &impl Store, key: &str, config_field: &mut Option<String>) -> bool {
    let Some(v) = config_field.clone().filter(|v| !v.trim().is_empty()) else {
        return false;
    };
    // N'écrase pas un secret plus récent déjà dans le trousseau.
    let already = store.get(key).ok().flatten().is_some();
    if already || store.set(key, &v).is_ok() {
        *config_field = None;
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Memory {
        map: RefCell<HashMap<String, String>>,
        broken: bool,
    }

    impl Store for Memory {
        fn get(&self, key: &str) -> Result<Option<String>, String> {
            if self.broken {
                return Err("pas de trousseau".into());
            }
            Ok(self.map.borrow().get(key).cloned())
        }
        fn set(&self, key: &str, value: &str) -> Result<(), String> {
            if self.broken {
                return Err("pas de trousseau".into());
            }
            self.map.borrow_mut().insert(key.into(), value.into());
            Ok(())
        }
        fn delete(&self, key: &str) -> Result<(), String> {
            self.map.borrow_mut().remove(key);
            Ok(())
        }
    }

    #[test]
    fn write_prefers_keyring_and_falls_back_to_config() {
        let store = Memory::default();
        let mut field = Some("ancien".to_string());
        write(&store, DISCOGS_TOKEN, Some("tok"), &mut field);
        assert_eq!(field, None);
        assert_eq!(read(&store, DISCOGS_TOKEN, &field).as_deref(), Some("tok"));

        let broken = Memory { broken: true, ..Default::default() };
        let mut field = None;
        write(&broken, DISCOGS_TOKEN, Some("tok"), &mut field);
        assert_eq!(field.as_deref(), Some("tok"));
        assert_eq!(read(&broken, DISCOGS_TOKEN, &field).as_deref(), Some("tok"));

        write(&store, DISCOGS_TOKEN, None, &mut field);
        assert_eq!((field, read(&store, DISCOGS_TOKEN, &None)), (None, None));
    }

    #[test]
    fn migrate_moves_plaintext_secret_without_losing_it() {
        let store = Memory::default();
        let mut field = Some("tok".to_string());
        assert!(migrate(&store, SPOTIFY_REFRESH, &mut field));
        assert_eq!(field, None);
        assert_eq!(store.get(SPOTIFY_REFRESH).unwrap().as_deref(), Some("tok"));
        assert!(!migrate(&store, SPOTIFY_REFRESH, &mut field));

        let broken = Memory { broken: true, ..Default::default() };
        let mut field = Some("tok".to_string());
        assert!(!migrate(&broken, SPOTIFY_REFRESH, &mut field));
        assert_eq!(field.as_deref(), Some("tok"));
    }
}

#[cfg(test)]
mod real_keyring {
    /// Trousseau réel de la machine : `cargo test -- --ignored real_keyring`.
    #[test]
    #[ignore]
    fn real_keyring_roundtrip() {
        use super::{Keyring, Store};
        let k = "crate-selftest";
        Keyring.set(k, "ok").unwrap();
        assert_eq!(Keyring.get(k).unwrap().as_deref(), Some("ok"));
        Keyring.delete(k).unwrap();
        assert_eq!(Keyring.get(k).unwrap(), None);
    }
}
