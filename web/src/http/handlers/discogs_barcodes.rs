use laravel::prelude::*;

use crate::actions::collection;
use crate::models::DiscogsSearchResult;

pub async fn show(Params(code): Params<String>) -> laravel::Result<Json<Vec<DiscogsSearchResult>>> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if !(8..=14).contains(&code.len()) || !code.bytes().all(|b| b.is_ascii_digit()) {
        laravel::abort!(400, "barcode: 8 to 14 digits");
    }

    let results = collection::discogs()?.search_barcode(&code).await.map_err(|e| laravel::abort_with(502, e))?;

    Ok(Json(results))
}
