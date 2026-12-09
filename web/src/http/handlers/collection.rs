use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::actions::collection;
use laravel::prelude::*;

use crate::models::{User, Vinyl};
use crate::support::shared::{SortKey, VinylFilters};

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let filters = VinylFilters { sort: Some(SortKey::Artist), ..Default::default() };
    let vinyls: Vec<_> = collection::list(&user, &filters).await?.iter().map(|v| v.public()).collect();
    let discogs = std::env::var("DISCOGS_TOKEN").is_ok_and(|t| !t.trim().is_empty());

    Ok(inertia::render("Collection", props! { vinyls, discogs }))
}

pub async fn update(Authenticated(user): Authenticated<User>, Params(id): Params<i64>, request: Request) -> laravel::Result<Redirect> {
    let changes: serde_json::Map<String, serde_json::Value> = request.json()?;
    let mut vinyl = Vinyl::find_owned(&user, id).await?;

    collection::update(&mut vinyl, &changes).await?;

    inertia::flash("toast", "Fiche enregistrée")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let vinyl = Vinyl::find_owned(&user, id).await?;
    let title = vinyl.title.clone();

    collection::remove(vinyl).await?;

    inertia::flash("toast", format!("{title} retiré de ta collection"))?;

    Ok(Redirect::back())
}
