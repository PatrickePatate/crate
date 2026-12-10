use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::wishes;
use crate::models::{User, Vinyl, Wish};

#[laravel::input]
#[validate(authenticated)]
pub struct NewWish {
    discogs_id: i64,
    #[validate(required, max_length(255))]
    artist: String,
    #[validate(required, max_length(255))]
    title: String,
    year: Option<i64>,
    #[validate(max_length(500))]
    cover_url: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let found = Wish::query().filter(Wish::user_id.eq(user.id)).order_by(Wish::id.desc()).get().await?;
    let mut owners = wishes::owners(&user, found.iter().map(|w| w.discogs_id).collect()).await?;
    let wishes: Vec<_> = found
        .into_iter()
        .map(|w| {
            let owners: Vec<_> = owners.remove(&w.discogs_id).unwrap_or_default().into_iter().map(|(name, handle)| serde_json::json!({ "name": name, "handle": handle })).collect();
            serde_json::json!({ "id": w.id, "discogs_id": w.discogs_id, "artist": w.artist, "title": w.title, "year": w.year, "cover_url": w.cover_url, "owners": owners })
        })
        .collect();

    Ok(inertia::render("Wishlist", props! { wishes }))
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(body): Valid<NewWish>) -> laravel::Result<Redirect> {
    let owned = Vinyl::owned_by(&user).filter(Vinyl::discogs_id.eq(body.discogs_id)).exists().await?;
    let taken = owned || Wish::query().filter(Wish::user_id.eq(user.id)).filter(Wish::discogs_id.eq(body.discogs_id)).exists().await?;

    if !taken {
        Wish::create()
            .user(&user)
            .discogs_id(body.discogs_id)
            .artist(body.artist)
            .title(body.title)
            .year(body.year)
            .cover_url(body.cover_url)
            .await?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let deleted = Wish::query().filter(Wish::user_id.eq(user.id)).filter(Wish::id.eq(id)).delete().await?;
    laravel::abort_if(deleted == 0, 404)?;

    Ok(Redirect::back())
}
