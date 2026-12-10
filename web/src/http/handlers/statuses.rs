use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::actions::social;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({ "incognito": user.incognito, "dnd": user.dnd }))
}

pub async fn update(Authenticated(mut user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let body: Map<String, Value> = request.json()?;
    social::set_modes(&mut user, &body).await?;

    if request.wants_json() || request.bearer_token().is_some() {
        return Ok(Json(json!({ "incognito": user.incognito, "dnd": user.dnd })).into_response());
    }
    Ok(Redirect::back().into_response())
}
