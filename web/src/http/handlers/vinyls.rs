use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde::Deserialize;

use crate::actions::collection;
use crate::models::{User, Vinyl, VinylView};
use crate::support::shared::{NewVinylRecord, VinylFilters};

#[derive(Deserialize)]
pub struct NewRemoteVinyl {
    #[serde(flatten)]
    record: NewVinylRecord,
    cover_url: Option<String>,
    cover_base64: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Json<Vec<VinylView>>> {
    let filters: VinylFilters = serde_urlencoded::from_str(request.uri().query().unwrap_or_default()).unwrap_or_default();

    Ok(Json(collection::listing(&user, &filters).await?))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<VinylView>> {
    Ok(Json(collection::full(&user, &Vinyl::find_owned(&user, id).await?).await?))
}

pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<(StatusCode, Json<VinylView>)> {
    let body: NewRemoteVinyl = json_body(&request)?;
    let vinyl = collection::add(&user, body.record, body.cover_url, body.cover_base64).await?;

    Ok((StatusCode::CREATED, Json(collection::full(&user, &vinyl).await?)))
}

pub async fn update(Authenticated(user): Authenticated<User>, Params(id): Params<i64>, request: Request) -> laravel::Result<Json<VinylView>> {
    let changes: serde_json::Map<String, serde_json::Value> = request.json()?;
    let mut vinyl = Vinyl::find_owned(&user, id).await?;

    collection::update(&mut vinyl, &changes).await?;

    Ok(Json(collection::full(&user, &vinyl).await?))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<StatusCode> {
    collection::remove(Vinyl::find_owned(&user, id).await?).await?;

    Ok(StatusCode::NO_CONTENT)
}

/// The desktop app sends the shared serde types as is, so decode through a JSON value...
pub fn json_body<T: serde::de::DeserializeOwned>(request: &Request) -> laravel::Result<T> {
    let value: serde_json::Value = request.json()?;

    serde_json::from_value(value).map_err(|e| laravel::abort_with(422, e.to_string()))
}
