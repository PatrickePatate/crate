use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::actions::social;
use crate::models::User;

pub async fn index(Authenticated(me): Authenticated<User>, Params(handle): Params<String>, request: Request) -> laravel::Result<Json<Vec<Value>>> {
    let friend = social::find_friend(&me, &handle).await?;
    let after = request.uri().query().and_then(|q| serde_urlencoded::from_str::<Vec<(String, i64)>>(q).ok()).and_then(|q| q.into_iter().find(|(k, _)| k == "after")).map_or(0, |(_, n)| n);

    Ok(Json(social::thread(&me, &friend, after).await?))
}

pub async fn store(Authenticated(me): Authenticated<User>, Params(handle): Params<String>, request: Request) -> laravel::Result<Response> {
    let friend = social::find_friend(&me, &handle).await?;
    let body: Map<String, Value> = request.json()?;
    let message = social::send(&me, &friend, &body).await?;

    if request.wants_json() || request.bearer_token().is_some() {
        return Ok((StatusCode::CREATED, Json(message)).into_response());
    }
    Ok(Redirect::back().into_response())
}
