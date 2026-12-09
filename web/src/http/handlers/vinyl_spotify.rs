use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use serde::Deserialize;

use crate::models::{User, Vinyl};
use crate::support::shared;

#[derive(Deserialize)]
pub struct SpotifyAlbum {
    album_id: Option<String>,
}

pub async fn update(Authenticated(user): Authenticated<User>, Params(id): Params<i64>, request: Request) -> laravel::Result<Json<shared::Vinyl>> {
    let SpotifyAlbum { album_id } = super::vinyls::json_body(&request)?;
    let mut vinyl = Vinyl::find_owned(&user, id).await?;

    update!(vinyl { spotify_album_id: album_id }).await?;

    Ok(Json(vinyl.public()))
}
