use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Value, json};

use crate::models::{Collection, Play, User, Vinyl};

/// Ce qu'un visiteur voit en tête d'un profil : identité, bio, photo, dernière écoute et shelves publiques.
pub async fn card(owner: &User) -> laravel::Result<Value> {
    let vinyls: HashMap<i64, Vinyl> = Vinyl::owned_by(owner).get().await?.into_iter().map(|v| (v.id, v)).collect();

    let last = if !owner.share_listening { None } else { Play::query().filter(Play::user_id.eq(owner.id)).order_by(Play::played_at.desc()).first().await? };
    let listening = last.and_then(|p| vinyls.get(&p.vinyl_id).map(|v| json!({ "vinyl": v.shared_by(owner), "played_at": p.played_at.to_string() })));

    let shelves = Collection::query().filter(Collection::user_id.eq(owner.id)).filter(Collection::public.eq(true)).order_by(Collection::is_favorites.desc()).order_by(Collection::position.asc()).get().await?;
    let ids: Vec<i64> = shelves.iter().map(|c| c.id).collect();
    let rows: Vec<(i64, i64, Option<String>)> = db::table("collection_vinyl").filter(col("collection_id").is_in(&ids)).select(["collection_id", "vinyl_id", "note"]).get().await?;
    let shelves: Vec<Value> = shelves
        .iter()
        .map(|c| {
            let items: Vec<Value> = rows
                .iter()
                .filter(|(cid, _, _)| *cid == c.id)
                .filter_map(|(_, vid, note)| vinyls.get(vid).map(|v| json!({ "vinyl": v.shared_by(owner), "note": note })))
                .collect();
            json!({ "id": c.id, "name": c.name, "items": items })
        })
        .filter(|s| s["items"].as_array().is_some_and(|i| !i.is_empty()))
        .collect();

    Ok(json!({
        "name": owner.name,
        "handle": owner.handle,
        "bio": owner.bio,
        "avatar": owner.avatar.as_ref().map(|f| format!("/avatars/{f}")),
        "live": owner.live_listening(),
        "listening": listening,
        "shelves": shelves,
    }))
}
