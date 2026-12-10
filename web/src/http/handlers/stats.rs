use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::actions::reports;
use crate::models::{User, Vinyl};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let stats = reports::stats(&Vinyl::owned_by(&user).get().await?);
    let discogs = std::env::var("DISCOGS_TOKEN").is_ok_and(|t| !t.trim().is_empty());

    Ok(inertia::render("Stats", props! { stats, discogs }))
}
