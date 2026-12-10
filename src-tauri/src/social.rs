//! Côté « potes » du desktop : présence publiée, menu de la barre système (potes, modes).

use std::time::Duration;

use tauri::menu::{CheckMenuItem, MenuItem, Submenu};
use tauri::{AppHandle, Manager, Wry};

use crate::commands::{self, AppState};
use crate::remote::{Friend, Presence, Status};
use crate::spotify::NowPlaying;

/// État partagé avec la barre système (mis à jour toutes les 30 s et à chaque bascule).
#[derive(Default)]
pub struct Social {
    pub status: Status,
    pub unread: i64,
}

/// Éléments du menu de la barre système qui dépendent du serveur.
pub struct TrayItems {
    pub friends: Submenu<Wry>,
    pub incognito: CheckMenuItem<Wry>,
    pub dnd: CheckMenuItem<Wry>,
}

const HEARTBEAT: Duration = Duration::from_secs(60);

pub fn friend_label(f: &Friend) -> String {
    let mut s = f.name.clone();
    if let Some(l) = &f.listening {
        s += &format!(" — {} · {}", l.artist, l.title);
    }
    if f.unread > 0 {
        s += &format!(" ({} non lu{})", f.unread, if f.unread > 1 { "s" } else { "" });
    }
    if f.dnd {
        s += " (ne pas déranger)";
    }
    s
}

/// Faut-il republier la présence ? Changement de morceau, arrêt, ou battement de cœur pendant l'écoute.
pub fn presence_due(prev: &Option<String>, now: &Option<String>, since_last: Duration) -> bool {
    prev != now || (now.is_some() && since_last >= HEARTBEAT)
}

/// Met à jour le cache et les cases du menu après lecture ou changement des modes.
pub fn apply_status(app: &AppHandle, status: Status) {
    app.state::<AppState>().social.lock().map(|mut s| s.status = status).ok();
    let items = app.state::<TrayItems>();
    let _ = items.incognito.set_checked(status.incognito);
    let _ = items.dnd.set_checked(status.dnd);
}

#[derive(Default)]
pub struct PresenceSync {
    key: Option<String>,
    sent: Option<std::time::Instant>,
}

impl PresenceSync {
    /// Publie ce qui joue (hors mode incognito), seulement quand c'est nécessaire.
    pub async fn push(&mut self, state: &AppState, np: Option<&NowPlaying>) {
        let playing = np.filter(|n| n.is_playing && !n.artist.is_empty());
        let key = playing.map(|n| format!("{}\u{0}{}", n.artist, n.track));
        let since = self.sent.map_or(Duration::MAX, |t| t.elapsed());
        if !presence_due(&self.key, &key, since) || state.social.lock().map(|s| s.status.incognito).unwrap_or(true) {
            return;
        }
        let Ok(Some(remote)) = commands::remote_of(state) else { return };
        let p = playing.map(|n| Presence {
            artist: n.artist.clone(),
            title: n.track.clone(),
            album: Some(n.album.clone()).filter(|a| !a.is_empty()),
            source: n.source.clone(),
        });
        if remote.set_presence(&state.http, p.as_ref()).await.is_ok() {
            self.key = key;
            self.sent = Some(std::time::Instant::now());
        }
    }
}

/// Toutes les 30 s : modes du compte, liste des potes (menu), messages non lus (infobulle).
pub fn spawn_refresh(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut shown: Vec<String> = vec![];
        loop {
            let state = app.state::<AppState>();
            let items = app.state::<TrayItems>();
            match commands::remote_of(&state) {
                Ok(Some(remote)) => {
                    let _ = items.friends.set_enabled(true);
                    let _ = items.incognito.set_enabled(true);
                    let _ = items.dnd.set_enabled(true);
                    if let Ok(status) = remote.status(&state.http).await {
                        apply_status(&app, status);
                    }
                    if let Ok(friends) = remote.friends(&state.http).await {
                        let unread = friends.iter().map(|f| f.unread).sum();
                        state.social.lock().map(|mut s| s.unread = unread).ok();
                        let labels: Vec<String> = friends.iter().map(|f| format!("{}\u{0}{}", f.handle, friend_label(f))).collect();
                        if labels != shown {
                            for it in items.friends.items().unwrap_or_default() {
                                let _ = items.friends.remove(&it);
                            }
                            for f in &friends {
                                if let Ok(it) = MenuItem::with_id(&app, format!("friend:{}", f.handle), friend_label(f), true, None::<&str>) {
                                    let _ = items.friends.append(&it);
                                }
                            }
                            if friends.is_empty() {
                                if let Ok(it) = MenuItem::with_id(&app, "no-friends", "Aucun pote pour l'instant", false, None::<&str>) {
                                    let _ = items.friends.append(&it);
                                }
                            }
                            shown = labels;
                        }
                    }
                }
                _ => {
                    let _ = items.friends.set_enabled(false);
                    let _ = items.incognito.set_enabled(false);
                    let _ = items.dnd.set_enabled(false);
                    state.social.lock().map(|mut s| s.unread = 0).ok();
                }
            }
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::Listening;

    fn friend(listening: bool, unread: i64, dnd: bool) -> Friend {
        Friend {
            handle: "lu".into(),
            name: "Lucie".into(),
            avatar_url: None,
            dnd,
            unread,
            listening: listening.then(|| Listening { artist: "Air".into(), title: "Alone".into(), album: None, source: "spotify".into(), at: "x".into() }),
        }
    }

    #[test]
    fn labels_friends() {
        assert_eq!(friend_label(&friend(false, 0, false)), "Lucie");
        assert_eq!(friend_label(&friend(true, 0, false)), "Lucie — Air · Alone");
        assert_eq!(friend_label(&friend(true, 2, true)), "Lucie — Air · Alone (2 non lus) (ne pas déranger)");
    }

    #[test]
    fn presence_is_pushed_on_change_and_heartbeat() {
        let a = Some("a".to_string());
        assert!(!presence_due(&None, &None, Duration::MAX));
        assert!(presence_due(&None, &a, Duration::ZERO));
        assert!(!presence_due(&a, &a, Duration::from_secs(10)));
        assert!(presence_due(&a, &a, Duration::from_secs(60)));
        assert!(presence_due(&a, &None, Duration::ZERO));
    }
}
