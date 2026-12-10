use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::http::handlers::api_tokens;
use crate::models::User;

/// Only a loopback address with a port: the token is sent there, so anything else would leak it.
pub fn valid_redirect(uri: &str) -> Option<url::Url> {
    let url = url::Url::parse(uri).ok()?;
    let ok = url.scheme() == "http"
        && matches!(url.host_str(), Some("127.0.0.1" | "localhost"))
        && url.port().is_some()
        && url.username().is_empty()
        && url.password().is_none();
    ok.then_some(url)
}

fn field<'a>(body: &'a Map<String, Value>, key: &str) -> &'a str {
    body.get(key).and_then(|v| v.as_str()).unwrap_or("")
}

#[laravel::query]
pub struct Connect {
    #[default]
    redirect_uri: String,
    #[default]
    state: String,
    #[default]
    name: String,
}

pub async fn show(Authenticated(_): Authenticated<User>, Query(c): Query<Connect>) -> laravel::Result<Page> {
    laravel::abort_if(valid_redirect(&c.redirect_uri).is_none(), 422)?;

    Ok(inertia::render("ConnectDesktop", props! { redirect_uri => c.redirect_uri, state => c.state, name => c.name }))
}

/// Approves (token in the redirect) or denies (`error=access_denied`) the desktop app's request.
pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let body: Map<String, Value> = request.json().unwrap_or_default();
    let mut url = valid_redirect(field(&body, "redirect_uri")).ok_or_else(|| laravel::abort_with(422, "redirect_uri invalide"))?;

    let approved = body.get("approve").and_then(|v| v.as_bool()).unwrap_or(false);
    let token = if approved { Some(api_tokens::issue(&user, Some(field(&body, "name"))).await?) } else { None };
    {
        let mut query = url.query_pairs_mut();
        match &token {
            Some(token) => query.append_pair("token", token),
            None => query.append_pair("error", "access_denied"),
        };
        query.append_pair("state", field(&body, "state"));
    }

    Ok(inertia::location(url)?.into_response())
}
