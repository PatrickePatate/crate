use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Invitation, User};

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    create!(Invitation { user_id: user.id, code: laravel::str::random(32) }).await?;

    inertia::flash("toast", "Invitation créée")?;

    Ok(Redirect::back())
}
