use laravel::auth::Authenticated;
use laravel::http::Download;

use crate::actions::reports;
use crate::models::{Collection, User};

pub async fn csv(Authenticated(user): Authenticated<User>) -> laravel::Result<Download> {
    let (views, names) = reports::export_rows(&user).await?;

    Ok(Download::new("crate-collection.csv", reports::to_csv(&views, &names)))
}

pub async fn json(Authenticated(user): Authenticated<User>) -> laravel::Result<Download> {
    let (views, _) = reports::export_rows(&user).await?;
    let collections = Collection::views(&user).await?;
    let body = serde_json::to_string_pretty(&serde_json::json!({ "collections": collections, "vinyls": views })).map_err(|e| laravel::abort_with(500, e.to_string()))?;

    Ok(Download::new("crate-collection.json", body))
}
