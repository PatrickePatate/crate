use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::models::{ApiToken, User};

/// Creates a token for one more desktop app; only the hash is stored, so the plain one is returned once.
pub async fn issue(user: &User, name: Option<&str>) -> laravel::Result<String> {
    let token = laravel::str::random(40);
    let name = name.map(str::trim).filter(|n| !n.is_empty()).unwrap_or("Desktop");

    create!(ApiToken { user_id: user.id, token: ApiTokens::hash(&token), name: name.chars().take(100).collect::<String>() }).await?;

    Ok(token)
}

/// Issues a token for one more desktop app, shown once; the others keep working.
pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    let body: serde_json::Map<String, serde_json::Value> = request.json().unwrap_or_default();

    inertia::flash("api_token", issue(&user, body.get("name").and_then(|n| n.as_str())).await?)?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let deleted = ApiToken::query().filter(ApiToken::user_id.eq(user.id)).filter(ApiToken::id.eq(id)).delete().await?;
    laravel::abort_if(deleted == 0, 404)?;

    Ok(Redirect::back())
}
