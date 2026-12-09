use laravel::prelude::*;

use crate::actions::collection;
use crate::models::DiscogsSearchResult;

#[laravel::query]
pub struct Search {
    #[default]
    #[validate(max_length(200))]
    q: String,
}

pub async fn show(Query(search): Query<Search>) -> laravel::Result<Json<Vec<DiscogsSearchResult>>> {
    let q = search.q.trim();
    if q.len() < 2 {
        return Ok(Json(vec![]));
    }

    let results = collection::discogs()?.search(q).await.map_err(|e| laravel::abort_with(502, e))?;

    Ok(Json(results))
}
