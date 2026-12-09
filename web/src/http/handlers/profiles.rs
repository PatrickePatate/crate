use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{THEMES, User};

/// What a desktop client needs from the server about its account...
pub async fn show(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({
        "name": user.name,
        "email": user.email,
        "theme": user.theme,
        "spotify_client_id": spotify_client_id(),
    }))
}

pub async fn update(Authenticated(mut user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let body: serde_json::Map<String, Value> = request.json()?;
    let theme = body.get("theme").and_then(Value::as_str).unwrap_or_default().to_string();
    laravel::abort_unless(THEMES.contains(&theme.as_str()), 422)?;

    update!(user { theme }).await?;

    if request.wants_json() {
        return Ok(Json(json!({ "theme": user.theme })).into_response());
    }
    Ok(Redirect::back().into_response())
}

pub fn spotify_client_id() -> Option<String> {
    std::env::var("SPOTIFY_CLIENT_ID").ok().filter(|id| !id.trim().is_empty())
}
