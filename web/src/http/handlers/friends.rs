use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{profile, wishes};
use crate::models::{Collection, User, Vinyl};

pub async fn index(Authenticated(me): Authenticated<User>) -> laravel::Result<Page> {
    let owned = Vinyl::query().pluck(Vinyl::user_id).await?;

    let mut friends = Vec::new();
    for mut user in User::query().filter(User::id.ne(me.id)).order_by(User::name.asc()).get().await? {
        if !user.visible_to(Some(&me)) {
            continue;
        }
        let handle = user.ensure_handle().await?;
        let count = owned.iter().filter(|&&id| id == user.id).count();
        friends.push(serde_json::json!({ "name": user.name, "handle": handle, "count": count }));
    }

    Ok(inertia::render("Friends", props! { friends }))
}

pub async fn show(Authenticated(me): Authenticated<User>, Params(handle): Params<String>) -> laravel::Result<Page> {
    let friend = User::find_by_handle(&handle).await?.or_abort(404)?;
    laravel::abort_unless(friend.visible_to(Some(&me)), 404)?;
    let vinyls: Vec<_> = Vinyl::owned_by(&friend).get().await?.iter().map(|v| v.shared_by(&friend)).collect();
    let (wishes, owned) = wishes::viewer_state(&me).await?;

    let collections: Vec<_> = Collection::views(&friend).await?.into_iter().filter(|c| c.count > 0).collect();
    let memberships = Collection::memberships(&friend).await?;

    let card = profile::card(&friend).await?;

    Ok(inertia::render("Friend", props! { friend => friend.name, card, vinyls, wishes, owned, collections, memberships }))
}
