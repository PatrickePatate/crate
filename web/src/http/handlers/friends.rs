use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{profile, social, wishes};
use crate::models::{Collection, Friendship, User, Vinyl};

pub async fn index(Authenticated(me): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let owned = Vinyl::query().pluck(Vinyl::user_id).await?;

    let friends: Vec<_> = social::friends(&me)
        .await?
        .into_iter()
        .map(|(user, mut card)| {
            card["count"] = owned.iter().filter(|&&id| id == user.id).count().into();
            card
        })
        .collect();
    let requests = social::request_cards(&me).await?;

    // Recherche minimale parmi les comptes visibles, hors moi et hors liens existants.
    let q = request.uri().query().and_then(|q| serde_urlencoded::from_str::<Vec<(String, String)>>(q).ok()).and_then(|q| q.into_iter().find(|(k, _)| k == "q")).map(|(_, v)| v.trim().to_lowercase()).unwrap_or_default();
    let mut found = Vec::new();
    if !q.is_empty() {
        for mut user in User::query().filter(User::id.ne(me.id)).order_by(User::name.asc()).get().await? {
            let handle = user.ensure_handle().await?;
            if user.visible_to(Some(&me)) && (user.name.to_lowercase().contains(&q) || handle.contains(&q)) && Friendship::between(&me, &user).await?.is_none() {
                found.push(serde_json::json!({ "name": user.name, "handle": handle }));
            }
        }
    }

    Ok(inertia::render("Friends", props! { friends, requests, found, q }))
}

/// Même liste pour l'API desktop (JSON).
pub async fn list(Authenticated(me): Authenticated<User>) -> laravel::Result<Json<Vec<serde_json::Value>>> {
    Ok(Json(social::friends(&me).await?.into_iter().map(|(_, card)| card).collect()))
}

pub async fn show(Authenticated(me): Authenticated<User>, Params(handle): Params<String>) -> laravel::Result<Page> {
    let friend = User::find_by_handle(&handle).await?.or_abort(404)?;
    laravel::abort_unless(friend.visible_to(Some(&me)), 404)?;
    let vinyls: Vec<_> = Vinyl::owned_by(&friend).get().await?.iter().map(|v| v.shared_by(&friend)).collect();
    let (wishes, owned) = wishes::viewer_state(&me).await?;

    let collections: Vec<_> = Collection::views(&friend).await?.into_iter().filter(|c| c.count > 0).collect();
    let memberships = Collection::memberships(&friend).await?;

    let card = profile::card(&friend).await?;
    let dnd = friend.dnd;
    let relation = Friendship::between(&me, &friend).await?.map_or("none", |f| f.state(&me));
    let handle = handle.clone();

    Ok(inertia::render("Friend", props! { friend => friend.name, handle, dnd, relation, card, vinyls, wishes, owned, collections, memberships }))
}
