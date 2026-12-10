use laravel::prelude::*;

use crate::actions::collection;
use laravel::auth::Authenticated;

use crate::models::{DiscogsSearchResult, Flagged, User, Vinyl};

#[laravel::query]
pub struct Search {
    #[default]
    #[validate(max_length(200))]
    q: String,
}

pub async fn show(Authenticated(user): Authenticated<User>, Query(search): Query<Search>) -> laravel::Result<Json<Vec<Flagged<DiscogsSearchResult>>>> {
    let q = search.q.trim();
    if q.len() < 2 {
        return Ok(Json(vec![]));
    }

    let results = collection::discogs()?.search(q).await.map_err(|e| laravel::abort_with(502, e))?;

    Ok(Json(Vinyl::flag_results(&user, results).await?))
}
