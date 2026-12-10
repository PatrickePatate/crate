use laravel::db::Json;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Map, Value, json};

use crate::models::{Friendship, Message, User};

const MAX_BODY: usize = 2000;

/// Un pote par son identifiant ; 404 si inconnu ou non visible (même règle que la page Potes).
pub async fn find_friend(me: &User, handle: &str) -> laravel::Result<User> {
    let friend = User::find_by_handle(handle).await?.or_abort(404)?;
    laravel::abort_unless(friend.is_friend_of(me).await?, 404)?;
    Ok(friend)
}

pub async fn unread_from(me: &User, friend: &User) -> laravel::Result<u64> {
    Message::query().filter(Message::to_user_id.eq(me.id)).filter(Message::from_user_id.eq(friend.id)).filter(Message::read_at.is_null()).count().await
}

/// Les potes avec leur écoute en direct et leurs messages non lus.
pub async fn friends(me: &User) -> laravel::Result<Vec<(User, Value)>> {
    let base = laravel::config().app.url.trim_end_matches('/').to_string();
    let mut out = Vec::new();
    for mut user in User::query().filter(User::id.ne(me.id)).order_by(User::name.asc()).get().await? {
        if !user.is_friend_of(me).await? {
            continue;
        }
        let handle = user.ensure_handle().await?;
        let card = json!({
            "handle": handle,
            "name": user.name,
            "avatar_url": user.avatar.as_ref().map(|f| format!("{base}/avatars/{f}")),
            "dnd": user.dnd,
            "unread": unread_from(me, &user).await?,
            "listening": user.live_listening(),
        });
        out.push((user, card));
    }
    Ok(out)
}

pub async fn set_modes(user: &mut User, body: &Map<String, Value>) -> laravel::Result<()> {
    let incognito = body.get("incognito").and_then(Value::as_bool).unwrap_or(user.incognito);
    let dnd = body.get("dnd").and_then(Value::as_bool).unwrap_or(user.dnd);
    update!(user { incognito, dnd }).await?;
    if incognito {
        clear_presence(user).await?;
    }
    Ok(())
}

pub async fn clear_presence(user: &mut User) -> laravel::Result<()> {
    update!(user { listening: None::<Json<Value>>, listening_at: None::<Timestamp> }).await?;
    Ok(())
}

/// `{"playing":null}` efface ; sinon {artist, title, album?, source, vinyl_id?}. Sans effet en incognito ou sans partage.
pub async fn set_presence(user: &mut User, body: &Map<String, Value>) -> laravel::Result<()> {
    if user.incognito || !user.share_listening {
        return Ok(());
    }
    if body.contains_key("playing") && !body.contains_key("artist") {
        return clear_presence(user).await;
    }
    let text = |k: &str| body.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let (Some(artist), Some(title), Some(source)) = (text("artist"), text("title"), text("source")) else {
        laravel::abort!(422);
    };
    laravel::abort_unless(["spotify", "system", "crate"].contains(&source.as_str()), 422)?;
    let listening = Json(json!({ "artist": artist, "title": title, "album": text("album"), "source": source, "vinyl_id": body.get("vinyl_id").and_then(Value::as_i64) }));
    update!(user { listening, listening_at: laravel::now() }).await?;
    Ok(())
}

/// Messages d'un fil, les plus récents d'abord limités à 100 puis remis dans l'ordre ; marque les reçus comme lus.
pub async fn thread(me: &User, friend: &User, after: i64) -> laravel::Result<Vec<Value>> {
    let mine = Message::from_user_id.eq(me.id) & Message::to_user_id.eq(friend.id);
    let theirs = Message::from_user_id.eq(friend.id) & Message::to_user_id.eq(me.id);
    let mut messages = Message::query().filter(mine | theirs).filter(Message::id.gt(after)).order_by(Message::id.desc()).limit(100).get().await?;
    messages.reverse();
    for m in messages.iter_mut().filter(|m| m.to_user_id == me.id && m.read_at.is_none()) {
        update!(m { read_at: laravel::now() }).await?;
    }
    Ok(messages.iter().map(|m| m.view(me.id)).collect())
}

pub async fn send(me: &User, friend: &User, body: &Map<String, Value>) -> laravel::Result<Value> {
    if friend.dnd {
        return Err(laravel::abort_with(403, format!("{} ne souhaite pas être dérangé", friend.name)));
    }

    let text = body.get("body").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    laravel::abort_if(text.as_ref().is_some_and(|t| t.chars().count() > MAX_BODY), 422)?;

    let recommendation = match body.get("recommendation").filter(|r| !r.is_null()) {
        None => None,
        Some(Value::Object(r)) => {
            let mut clean = Map::new();
            for k in ["artist", "title", "album", "cover_url", "spotify_url", "note"] {
                if let Some(v) = r.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
                    clean.insert(k.into(), v.into());
                }
            }
            if let Some(id) = r.get("discogs_id").and_then(Value::as_i64) {
                clean.insert("discogs_id".into(), id.into());
            }
            laravel::abort_unless(clean.contains_key("artist") && clean.contains_key("title"), 422)?;
            Some(Json(Value::Object(clean)))
        }
        Some(_) => laravel::abort!(422),
    };
    laravel::abort_if(text.is_none() && recommendation.is_none(), 422)?;

    let message = create!(Message { from_user_id: me.id, to_user_id: friend.id, body: text, recommendation }).await?;
    Ok(message.view(me.id))
}

/// Demande d'ami ; si l'autre m'avait déjà demandé, c'est accepté.
pub async fn request_friend(me: &User, other: &User) -> laravel::Result<()> {
    laravel::abort_unless(other.id != me.id && other.visible_to(Some(me)), 404)?;
    match Friendship::between(me, other).await? {
        None => {
            create!(Friendship { user_id: me.id, friend_id: other.id }).await?;
        }
        Some(mut f) if f.accepted_at.is_none() && f.friend_id == me.id => {
            update!(f { accepted_at: laravel::now() }).await?;
        }
        Some(_) => {}
    }
    Ok(())
}

/// Annule, refuse ou retire : supprime la ligne quel que soit son état.
pub async fn end_friendship(me: &User, other: &User) -> laravel::Result<()> {
    if let Some(f) = Friendship::between(me, other).await? {
        Friendship::query().filter(Friendship::id.eq(f.id)).delete().await?;
    }
    Ok(())
}

/// Demandes en attente : (utilisateur, reçue ?).
pub async fn requests(me: &User) -> laravel::Result<Vec<(User, bool)>> {
    let rows = Friendship::query().filter(Friendship::accepted_at.is_null()).filter(Friendship::user_id.eq(me.id) | Friendship::friend_id.eq(me.id)).get().await?;
    let mut out = Vec::new();
    for f in rows {
        let incoming = f.friend_id == me.id;
        if let Some(u) = User::find(if incoming { f.user_id } else { f.friend_id }).await? {
            out.push((u, incoming));
        }
    }
    Ok(out)
}

pub async fn request_cards(me: &User) -> laravel::Result<Vec<Value>> {
    let base = laravel::config().app.url.trim_end_matches('/').to_string();
    let mut out = Vec::new();
    for (mut u, incoming) in requests(me).await? {
        let handle = u.ensure_handle().await?;
        out.push(json!({ "handle": handle, "name": u.name, "avatar_url": u.avatar.as_ref().map(|f| format!("{base}/avatars/{f}")), "incoming": incoming }));
    }
    Ok(out)
}
