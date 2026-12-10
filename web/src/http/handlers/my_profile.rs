use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::http::{UploadedFile, header};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::Value;

use crate::actions::profile;
use crate::models::{Collection, User, Vinyl};

fn avatars_dir() -> std::path::PathBuf {
    std::env::var("CRATE_AVATARS").unwrap_or_else(|_| "storage/app/avatars".into()).into()
}

/// Mon profil : bio, photo, et choix des shelves publiques avec un mot par disque.
pub async fn show(Authenticated(mut me): Authenticated<User>) -> laravel::Result<Page> {
    me.ensure_handle().await?;
    let card = profile::card(&me).await?;
    let collections = Collection::views(&me).await?;
    let members = Collection::memberships(&me).await?;
    let notes: Vec<(i64, i64, Option<String>)> = db::table("collection_vinyl")
        .filter(col("collection_id").is_in(&collections.iter().map(|c| c.id).collect::<Vec<_>>()))
        .select(["collection_id", "vinyl_id", "note"])
        .get()
        .await?;
    let vinyls: Vec<Value> = Vinyl::owned_by(&me)
        .get()
        .await?
        .iter()
        .filter(|v| members.contains_key(&v.id))
        .map(|v| serde_json::json!({ "id": v.id, "artist": v.artist, "title": v.title, "cover": v.public().cover_path }))
        .collect();
    let notes: Vec<Value> = notes.into_iter().map(|(c, v, n)| serde_json::json!({ "collection_id": c, "vinyl_id": v, "note": n })).collect();
    let visibility = me.visibility.clone();

    Ok(inertia::render("Profile", props! { card, collections, vinyls, notes, visibility }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Details {
    #[validate(max_length(300))]
    bio: Option<String>,
    #[validate(image, max_kilobytes(2048))]
    avatar: Option<UploadedFile>,
    // Inertia envoie les booléens d'un FormData en "1" / "0".
    remove_avatar: Option<String>,
}

pub async fn update(Authenticated(mut me): Authenticated<User>, Valid(form): Valid<Details>) -> laravel::Result<Redirect> {
    let bio = form.bio.map(|b| b.trim().to_string()).filter(|b| !b.is_empty());
    let old = me.avatar.clone();
    let remove = matches!(form.remove_avatar.as_deref(), Some("1" | "true" | "on"));
    let mut avatar = if remove { None } else { old.clone() };

    if let Some(file) = form.avatar {
        // Le nom change à chaque envoi : le cache navigateur ne garde pas l'ancienne photo.
        let ext = file.extension().unwrap_or("jpg");
        let name = format!("{}-{}.{ext}", me.id, laravel::now().timestamp().as_second());
        let bytes = file.bytes().await.map_err(laravel::Error::from)?;
        tokio::fs::create_dir_all(avatars_dir()).await.map_err(laravel::Error::from)?;
        tokio::fs::write(avatars_dir().join(&name), bytes).await.map_err(laravel::Error::from)?;
        avatar = Some(name);
    }

    update!(me { bio, avatar: avatar.clone() }).await?;
    if let Some(old) = old.filter(|o| Some(o) != avatar.as_ref()) {
        let _ = tokio::fs::remove_file(avatars_dir().join(old)).await;
    }

    inertia::flash("toast", "Profil enregistré")?;
    Ok(Redirect::back())
}

/// Public, comme les pochettes : une balise <img> n'envoie pas de jeton.
pub async fn avatar(Params(file): Params<String>) -> Response {
    let valid = file.split_once('.').is_some_and(|(stem, ext)| {
        stem.chars().all(|c| c.is_ascii_digit() || c == '-') && ["jpg", "png", "gif", "bmp", "webp"].contains(&ext)
    });
    if !valid {
        return StatusCode::NOT_FOUND.into_response();
    }
    let kind = match file.rsplit('.').next() {
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("bmp") => "image/bmp",
        Some("webp") => "image/webp",
        _ => "image/jpeg",
    };
    match tokio::fs::read(avatars_dir().join(&file)).await {
        Ok(bytes) => ([(header::CONTENT_TYPE, kind), (header::CACHE_CONTROL, "public, max-age=86400")], bytes).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

/// `{ "public": bool }` : affiche ou retire une collection du profil.
pub async fn shelf(Authenticated(me): Authenticated<User>, Params(id): Params<i64>, request: Request) -> laravel::Result<Redirect> {
    let body: Value = request.json()?;
    let mut collection = Collection::find_owned(&me, id).await?;
    collection.update().public(body["public"].as_bool().unwrap_or(false)).await?;

    Ok(Redirect::back())
}

/// `{ "note": "…" }` : le petit mot affiché sous un disque d'une shelf.
pub async fn note(Authenticated(me): Authenticated<User>, Params((id, vinyl)): Params<(i64, i64)>, request: Request) -> laravel::Result<Redirect> {
    let body: Value = request.json()?;
    let note = body["note"].as_str().map(str::trim).filter(|n| !n.is_empty()).map(String::from);
    laravel::abort_if(note.as_ref().is_some_and(|n| n.chars().count() > 300), 422)?;
    let collection = Collection::find_owned(&me, id).await?;
    db::table("collection_vinyl").filter(col("collection_id").eq(collection.id)).filter(col("vinyl_id").eq(vinyl)).update(db::values! { note: note }).await?;

    Ok(Redirect::back())
}
