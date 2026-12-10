//! Lecture en cours dans n'importe quel lecteur du système (repli quand Spotify ne joue pas).
//! Linux : MPRIS via zbus (déjà compilé pour ashpd, donc aucune nouvelle dépendance lourde,
//! contrairement à la crate `mpris` qui tire libdbus). Windows : SMTC.

use crate::spotify::NowPlaying;

/// Cœur commun : `None` sans titre ; état « en lecture » d'après le statut MPRIS / SMTC.
#[allow(dead_code)]
pub fn to_now_playing(playing: bool, artists: &[String], title: &str, album: &str, length_us: i64, art: Option<&str>) -> Option<NowPlaying> {
    let title = title.trim();
    if title.is_empty() {
        return None;
    }
    Some(NowPlaying {
        is_playing: playing,
        track: title.to_string(),
        artist: artists.iter().map(|a| a.trim()).filter(|a| !a.is_empty()).collect::<Vec<_>>().join(", "),
        album: album.trim().to_string(),
        album_id: None,
        // Seules les pochettes en ligne sont affichables (pas file://).
        image: art.filter(|a| a.starts_with("http")).map(String::from),
        progress_ms: 0,
        duration_ms: length_us.max(0) / 1000,
        device: None,
        source: "system".into(),
    })
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::collections::HashMap;
    use zbus::OwnedVariant as OwnedValue;

    #[zbus::proxy(interface = "org.mpris.MediaPlayer2.Player", default_path = "/org/mpris/MediaPlayer2")]
    trait Player {
        #[zbus(property)]
        fn metadata(&self) -> zbus::Result<HashMap<String, OwnedValue>>;
        #[zbus(property)]
        fn playback_status(&self) -> zbus::Result<String>;
    }

    fn text(md: &HashMap<String, OwnedValue>, key: &str) -> String {
        md.get(key).and_then(|v| <&str>::try_from(&**v).ok()).unwrap_or("").to_string()
    }

    /// Métadonnées MPRIS (`xesam:*`) → lecture en cours.
    pub fn from_mpris(status: &str, md: &HashMap<String, OwnedValue>) -> Option<NowPlaying> {
        let artists = md.get("xesam:artist").and_then(|v| v.try_clone().ok()).and_then(|v| Vec::<String>::try_from(v).ok()).unwrap_or_default();
        let length = md.get("mpris:length").and_then(|v| i64::try_from(&**v).ok()).unwrap_or(0);
        to_now_playing(status == "Playing", &artists, &text(md, "xesam:title"), &text(md, "xesam:album"), length, Some(&text(md, "mpris:artUrl")))
    }

    async fn player(conn: &zbus::Connection, name: &str) -> Option<NowPlaying> {
        let p = PlayerProxy::builder(conn).destination(name.to_string()).build().await.ok()?;
        from_mpris(&p.playback_status().await.ok()?, &p.metadata().await.ok()?)
    }

    pub async fn now_playing() -> Option<NowPlaying> {
        let conn = zbus::Connection::session().await.ok()?;
        let names = zbus::fdo::DBusProxy::new(&conn).await.ok()?.list_names().await.ok()?;
        let mut paused = None;
        for n in names.iter().filter(|n| n.starts_with("org.mpris.MediaPlayer2.")) {
            let Ok(Some(np)) = tokio::time::timeout(std::time::Duration::from_secs(2), player(&conn, n)).await else { continue };
            if np.is_playing {
                return Some(np);
            }
            paused.get_or_insert(np);
        }
        paused
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use zbus::Variant as Value;

        #[test]
        fn maps_mpris_metadata() {
            let ov = |v: Value| OwnedValue::try_from(v).unwrap();
            let mut md = HashMap::new();
            md.insert("xesam:title".to_string(), ov(Value::from("One More Time")));
            md.insert("xesam:album".to_string(), ov(Value::from("Discovery")));
            md.insert("xesam:artist".to_string(), ov(Value::from(vec!["Daft Punk"])));
            md.insert("mpris:length".to_string(), ov(Value::from(320_000_000i64)));
            let np = from_mpris("Playing", &md).unwrap();
            assert_eq!((np.artist.as_str(), np.track.as_str(), np.album.as_str()), ("Daft Punk", "One More Time", "Discovery"));
            assert!(np.is_playing && np.duration_ms == 320_000 && np.source == "system");
            assert!(!from_mpris("Paused", &md).unwrap().is_playing);
            assert!(from_mpris("Playing", &HashMap::new()).is_none());
        }
    }
}

// Non compilé ni testé ici (pas de cible Windows) : à vérifier au prochain build Windows.
#[cfg(windows)]
mod platform {
    use super::*;
    use windows::Media::Control::{GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};

    fn read() -> Option<NowPlaying> {
        let session = Manager::RequestAsync().ok()?.join().ok()?.GetCurrentSession().ok()?;
        let props = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let playing = session.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? == Status::Playing;
        to_now_playing(playing, &[props.Artist().ok()?.to_string()], &props.Title().ok()?.to_string(), &props.AlbumTitle().ok()?.to_string(), 0, None)
    }

    pub async fn now_playing() -> Option<NowPlaying> {
        tauri::async_runtime::spawn_blocking(read).await.ok().flatten()
    }
}

// shortcut: macOS n'a pas d'API publique de lecture en cours (MediaRemote est privée et bloquée
// depuis macOS 15.4) ; à reprendre si Apple en ouvre une, ou via un script AppleScript Music/Spotify.
#[cfg(not(any(target_os = "linux", windows)))]
mod platform {
    pub async fn now_playing() -> Option<super::NowPlaying> {
        None
    }
}

pub use platform::now_playing;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_a_title_and_filters_art() {
        assert!(to_now_playing(true, &["A".into()], "  ", "", 0, None).is_none());
        let np = to_now_playing(false, &["A".into(), "B".into()], "T", " Al ", 1_500_000, Some("file:///x.png")).unwrap();
        assert_eq!((np.artist.as_str(), np.album.as_str(), np.duration_ms, np.image), ("A, B", "Al", 1500, None));
    }
}
