use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::actions::social;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<User>().await?;
        let friend_requests = match &user {
            Some(me) => social::requests(me).await?.iter().filter(|(_, incoming)| *incoming).count(),
            None => 0,
        };
        Ok(props! {
            friend_requests,
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            theme => user.map(|user| user.theme).unwrap_or_else(|| "jazz".into()),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
