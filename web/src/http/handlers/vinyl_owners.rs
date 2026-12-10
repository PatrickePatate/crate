use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::wishes;
use crate::models::{User, Vinyl};

/// Who else owns this release...
pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Vec<Value>>> {
    let vinyl = Vinyl::find_owned(&user, id).await?;
    let mut owners = wishes::owners(&user, vec![vinyl.discogs_id]).await?;

    let owners = owners.remove(&vinyl.discogs_id).unwrap_or_default();

    Ok(Json(owners.into_iter().map(|(name, handle)| json!({ "name": name, "handle": handle })).collect()))
}
