use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::actions::social;
use crate::models::User;

pub async fn update(Authenticated(mut user): Authenticated<User>, request: Request) -> laravel::Result<StatusCode> {
    let body: Map<String, Value> = request.json()?;
    social::set_presence(&mut user, &body).await?;
    Ok(StatusCode::NO_CONTENT)
}
