use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::models::User;

/// Issues a fresh token for the desktop app, shown once; the old one stops working...
pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    let token = laravel::str::random(40);

    update!(user { api_token: ApiTokens::hash(&token) }).await?;

    inertia::flash("api_token", token)?;

    Ok(Redirect::back())
}
