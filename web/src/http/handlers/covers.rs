use laravel::http::header;
use laravel::prelude::*;

use crate::support::covers;

/// Public: an <img> tag can't send a bearer token, and covers are Discogs artwork anyway...
pub async fn show(Params(file): Params<String>) -> Response {
    let Some(id) = file.strip_suffix(".jpg").and_then(|id| id.parse::<i64>().ok()) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    match tokio::fs::read(covers::path(id)).await {
        Ok(bytes) => (
            [(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "public, max-age=86400")],
            bytes,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}
