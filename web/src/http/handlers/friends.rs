use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::wishes;
use crate::models::{User, Vinyl};

pub async fn index(Authenticated(me): Authenticated<User>) -> laravel::Result<Page> {
    let owned = Vinyl::query().pluck(Vinyl::user_id).await?;

    let mut friends = Vec::new();
    for mut user in User::query().filter(User::id.ne(me.id)).order_by(User::name.asc()).get().await? {
        let handle = user.ensure_handle().await?;
        let count = owned.iter().filter(|&&id| id == user.id).count();
        friends.push(serde_json::json!({ "name": user.name, "handle": handle, "count": count }));
    }

    Ok(inertia::render("Friends", props! { friends }))
}

pub async fn show(Authenticated(me): Authenticated<User>, Params(handle): Params<String>) -> laravel::Result<Page> {
    let friend = User::find_by_handle(&handle).await?.or_abort(404)?;
    let vinyls: Vec<_> = Vinyl::owned_by(&friend).get().await?.iter().map(Vinyl::public).collect();
    let (wishes, owned) = wishes::viewer_state(&me).await?;

    Ok(inertia::render("Friend", props! { friend => friend.name, vinyls, wishes, owned }))
}
