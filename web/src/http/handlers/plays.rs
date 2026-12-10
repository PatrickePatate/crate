use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Play, User, Vinyl};

fn view(p: &Play) -> Value {
    json!({ "id": p.id, "vinyl_id": p.vinyl_id, "played_at": p.played_at.to_string(), "source": p.source })
}

/// Recent plays across the collection, newest first.
pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Json<Vec<Value>>> {
    let limit = request.uri().query().and_then(|q| serde_urlencoded::from_str::<Vec<(String, u32)>>(q).ok()).and_then(|q| q.into_iter().find(|(k, _)| k == "limit")).map_or(20, |(_, n)| n.clamp(1, 200));
    let plays = Play::query().filter(Play::user_id.eq(user.id)).order_by(Play::played_at.desc()).limit(limit as u64).get().await?;

    Ok(Json(plays.iter().map(view).collect()))
}

/// `{ count, last_played_at, recent[] }` for one record of the caller's.
pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let vinyl = Vinyl::find_owned(&user, id).await?;
    let query = || Play::query().filter(Play::vinyl_id.eq(vinyl.id));
    let count = query().count().await?;
    let recent = query().order_by(Play::played_at.desc()).limit(10).get().await?;

    Ok(Json(json!({ "count": count, "last_played_at": recent.first().map(|p| p.played_at.to_string()), "recent": recent.iter().map(view).collect::<Vec<_>>() })))
}

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<(StatusCode, Json<Value>)> {
    let vinyl = Vinyl::find_owned(&user, id).await?;
    let play = create!(Play { user_id: user.id, vinyl_id: vinyl.id, played_at: laravel::now(), source: "spotify" }).await?;

    Ok((StatusCode::CREATED, Json(view(&play))))
}
