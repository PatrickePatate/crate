use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::Value;

use crate::actions::social;
use crate::models::User;

pub async fn index(Authenticated(me): Authenticated<User>) -> laravel::Result<Json<Vec<Value>>> {
    Ok(Json(social::request_cards(&me).await?))
}

pub async fn store(Authenticated(me): Authenticated<User>, Params(handle): Params<String>, request: Request) -> laravel::Result<Response> {
    let other = User::find_by_handle(&handle).await?.or_abort(404)?;
    social::request_friend(&me, &other).await?;
    Ok(done(&request))
}

pub async fn destroy(Authenticated(me): Authenticated<User>, Params(handle): Params<String>, request: Request) -> laravel::Result<Response> {
    let other = User::find_by_handle(&handle).await?.or_abort(404)?;
    social::end_friendship(&me, &other).await?;
    Ok(done(&request))
}

fn done(request: &Request) -> Response {
    if request.wants_json() || request.bearer_token().is_some() { StatusCode::NO_CONTENT.into_response() } else { Redirect::back().into_response() }
}
