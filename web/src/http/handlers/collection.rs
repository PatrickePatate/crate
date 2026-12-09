use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::actions::collection;
use crate::models::User;
use crate::support::shared::{SortKey, VinylFilters};

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let filters = VinylFilters { sort: Some(SortKey::Artist), ..Default::default() };
    let vinyls: Vec<_> = collection::list(&user, &filters).await?.iter().map(|v| v.public()).collect();
    let discogs = std::env::var("DISCOGS_TOKEN").is_ok_and(|t| !t.trim().is_empty());

    Ok(inertia::render("Collection", props! { vinyls, discogs }))
}
