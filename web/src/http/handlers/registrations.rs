use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::collection;
use crate::models::{Invitation, User};

#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create(Params(code): Params<String>) -> laravel::Result<Page> {
    Invitation::pending(&code).await?.or_abort(404)?;

    Ok(inertia::render("auth/Register", props! { code }))
}

pub async fn store(
    auth: Auth<User>,
    Params(code): Params<String>,
    Valid(form): Valid<SignUp>,
) -> laravel::Result<Redirect> {
    let mut invitation = Invitation::pending(&code).await?.or_abort(404)?;

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        email_verified_at: laravel::now(),
        password: &form.password,
        theme: "jazz",
        visibility: "friends",
        share_notes: false,
        share_purchase: false,
        share_listening: true,
    })
    .await?;

    update!(invitation { accepted_at: laravel::now() }).await?;

    auth.login(&user).await?;

    Ok(redirect!(collection::index))
}
