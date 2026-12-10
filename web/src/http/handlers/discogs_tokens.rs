use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

/// Le token Discogs partagé par les clients desktop du compte (null si aucun).
/// Stocké chiffré avec APP_KEY (déchiffré ici, jamais exposé ailleurs).
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let token = user.discogs_token.as_deref().map(laravel::crypt::decrypt_string).transpose()?;
    Ok(Json(json!({ "token": token })))
}

pub async fn update(Authenticated(mut user): Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let body: serde_json::Map<String, Value> = request.json()?;
    let token = body.get("token").and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty());
    let discogs_token = token.map(laravel::crypt::encrypt_string).transpose()?;

    update!(user { discogs_token }).await?;

    Ok(Json(json!({ "token": token })))
}
