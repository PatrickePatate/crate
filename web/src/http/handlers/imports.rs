use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::imports;
use crate::models::{Import, User};

fn view(import: Option<Import>) -> Value {
    match import {
        Some(i) => json!({ "id": i.id, "kind": i.kind, "source": i.source, "status": i.status, "total": i.total, "done": i.done, "failed": i.failed, "error": i.error }),
        None => Value::Null,
    }
}

/// Polled by the UI: the latest import or price refresh, or null.
pub async fn show(Authenticated(user): Authenticated<User>, Params(kind): Params<String>) -> laravel::Result<Json<Value>> {
    let kind = match kind.as_str() {
        "collection" => "collection",
        "prices" => "prices",
        _ => laravel::abort!(404),
    };

    Ok(Json(view(imports::latest(&user, kind).await?)))
}

pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    let body: Value = request.json()?;
    let username = body["username"].as_str().unwrap_or_default();
    imports::start_collection_import(&user, username).await?;

    inertia::flash("toast", "Import lancé")?;

    Ok(Redirect::back())
}

pub async fn refresh_prices(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    imports::start_price_refresh(&user).await?;

    inertia::flash("toast", "Mise à jour des prix lancée")?;

    Ok(Redirect::back())
}
