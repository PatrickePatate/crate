use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::actions::collection;
use crate::models::{DiscogsRelease, User};

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<DiscogsRelease>> {
    let release = collection::discogs()?.release(id).await.map_err(|e| laravel::abort_with(502, e))?;

    Ok(Json(release))
}

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let release = collection::discogs()?.release(id).await.map_err(|e| laravel::abort_with(502, e))?;
    let vinyl = collection::add_release(&user, release).await?;

    inertia::flash("toast", format!("{} — {} ajouté à ta collection", vinyl.artist, vinyl.title))?;

    Ok(Redirect::back())
}
