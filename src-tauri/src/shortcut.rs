use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager};

/// Défaut volontairement rare (Ctrl+K est pris partout).
pub const DEFAULT: &str = "Super+Alt+V";

/// Raccourci effectivement actif, tel que le système le décrit (affiché dans la palette).
#[derive(Default)]
pub struct ActiveShortcut(pub Mutex<Option<String>>);

pub fn is_wayland() -> bool {
    cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some()
}

/// Durée de l'animation de fermeture jouée par l'interface (voir Overlay.vue).
const CLOSE_MS: u64 = 200;
static CLOSING: AtomicBool = AtomicBool::new(false);

/// Ferme l'overlay : l'interface joue son animation, puis la fenêtre, devenue entièrement
/// transparente, est cachée (l'animation de fermeture de GNOME ne montre alors rien).
pub fn hide<R: tauri::Runtime>(w: &tauri::WebviewWindow<R>) {
    if CLOSING.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = w.emit("overlay-closing", ());
    let w = w.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(CLOSE_MS));
        let _ = w.hide();
        let _ = w.emit("overlay-hidden", ());
        CLOSING.store(false, Ordering::SeqCst);
    });
}

pub fn toggle_overlay(app: &AppHandle) {
    let Some(w) = app.get_webview_window("main") else { return };
    if w.is_visible().unwrap_or(false) {
        hide(&w);
    } else {
        show(&w);
    }
}

pub fn show<R: tauri::Runtime>(w: &tauri::WebviewWindow<R>) {
    // Overlay : couvre l'écran courant (fenêtre transparente, sans bordure).
    // Linux : maximisée (garde la transparence, contrairement au plein écran sous GNOME),
    // l'état persiste entre deux affichages : plus de redimensionnement à chaque ouverture.
    if cfg!(target_os = "linux") {
        let _ = w.maximize();
    } else if let Ok(Some(m)) = w.current_monitor().or_else(|_| w.primary_monitor()) {
        let _ = w.set_position(*m.position());
        let _ = w.set_size(*m.size());
    }
    let _ = w.show();
    let _ = w.set_focus();
    let _ = w.emit("palette-shown", ());
}

/// Enregistre le raccourci global. Sous Wayland, passe par le portail XDG (le compositeur
/// demande confirmation et garde la main sur la touche : la modifier = réglages du bureau).
pub fn register(app: &AppHandle, accel: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if is_wayland() {
        let app = app.clone();
        let trigger = to_portal_trigger(accel);
        tauri::async_runtime::spawn(async move {
            if let Err(e) = portal_listen(app, trigger).await {
                eprintln!("raccourci global (portail) : {e}");
            }
        });
        return Ok(());
    }
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    let gs = app.global_shortcut();
    gs.unregister_all().map_err(|e| e.to_string())?;
    gs.register(accel)
        .map_err(|e| format!("Raccourci « {accel} » invalide ou déjà utilisé : {e}"))?;
    *app.state::<ActiveShortcut>().0.lock().unwrap() = Some(accel.to_string());
    Ok(())
}

#[cfg(target_os = "linux")]
async fn portal_listen(app: AppHandle, trigger: String) -> Result<(), ashpd::Error> {
    use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
    use futures_util::StreamExt;

    // Sans ça, le portail attribue l'app au processus parent (terminal, IDE…) et lie le
    // raccourci à la mauvaise application. Doit précéder tout autre appel au portail.
    ensure_desktop_entry(&app.config().identifier);
    let app_id = app.config().identifier.parse::<ashpd::AppID>()?;
    if let Err(e) = ashpd::register_host_app(app_id).await {
        eprintln!("enregistrement auprès du portail : {e}");
    }
    let gs = GlobalShortcuts::new().await?;
    // Après un redémarrage rapide (hot reload), le portail peut laisser la demande sans
    // réponse : on recrée la session plutôt que d'attendre indéfiniment.
    let mut attempt = 0;
    let (session, bound) = loop {
        attempt += 1;
        let session = gs.create_session(Default::default()).await?;
        let shortcut = NewShortcut::new("toggle-palette", "Ouvrir la palette Crate")
            .preferred_trigger(trigger.as_str());
        let shortcuts = [shortcut];
        let req = gs.bind_shortcuts(&session, &shortcuts, None, Default::default());
        // Long délai : la première fois, GNOME attend que l'utilisateur confirme la touche.
        match tokio::time::timeout(std::time::Duration::from_secs(60), req).await {
            Ok(r) => break (session, r?.response()?),
            Err(_) if attempt < 3 => {
                eprintln!("raccourci global : pas de réponse du portail, nouvel essai");
                let _ = session.close().await;
            }
            Err(_) => {
                eprintln!("raccourci global : le portail ne répond pas, redémarre Crate");
                return Ok(());
            }
        }
    };
    let _keep_alive = session;
    let desc = bound.shortcuts().first().map(|s| s.trigger_description().to_string());
    *app.state::<ActiveShortcut>().0.lock().unwrap() = desc;

    let mut activated = gs.receive_activated().await?;
    while let Some(ev) = activated.next().await {
        if ev.shortcut_id() == "toggle-palette" {
            toggle_overlay(&app);
        }
    }
    Ok(())
}

/// Le portail n'accepte un app ID que s'il existe un `<app_id>.desktop`. Les paquets en
/// installent un ; en dev (ou binaire nu) on en crée un dans ~/.local/share/applications.
#[cfg(target_os = "linux")]
fn ensure_desktop_entry(app_id: &str) {
    let Some(dir) = std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")))
        .map(|d| d.join("applications"))
    else {
        return;
    };
    let path = dir.join(format!("{app_id}.desktop"));
    let in_system = ["/usr/share/applications", "/usr/local/share/applications"]
        .iter()
        .any(|d| std::path::Path::new(d).join(format!("{app_id}.desktop")).is_file());
    if path.is_file() || in_system {
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=Crate\nComment=Ma collection de vinyles\nExec=\"{}\"\nIcon=media-optical\nTerminal=false\nCategories=AudioVideo;Audio;\nNoDisplay=true\n",
        exe.display()
    );
    if let Err(e) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, entry)) {
        eprintln!("fichier .desktop : {e}");
    }
}

/// "Super+Alt+V" (format Tauri) -> "LOGO+ALT+v" (spec XDG shortcuts).
pub fn to_portal_trigger(accel: &str) -> String {
    accel
        .split('+')
        .map(|part| match part.trim().to_lowercase().as_str() {
            "super" | "meta" | "cmd" | "command" => "LOGO".to_string(),
            "ctrl" | "control" | "commandorcontrol" | "cmdorctrl" => "CTRL".to_string(),
            "alt" | "option" => "ALT".to_string(),
            "shift" => "SHIFT".to_string(),
            key if key.len() == 1 => key.to_string(),
            _ => part.trim().to_string(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

#[cfg(test)]
mod tests {
    use super::to_portal_trigger;

    #[test]
    fn converts_tauri_accelerator_to_xdg_trigger() {
        assert_eq!(to_portal_trigger("Super+Alt+V"), "LOGO+ALT+v");
        assert_eq!(to_portal_trigger("Ctrl+Shift+Space"), "CTRL+SHIFT+Space");
        assert_eq!(to_portal_trigger("Control+F1"), "CTRL+F1");
    }
}
