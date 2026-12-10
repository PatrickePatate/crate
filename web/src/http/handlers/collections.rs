use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use serde_json::Value;

use crate::models::{Collection, CollectionView, User, Vinyl, VinylView, clean_kind, clean_name};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<CollectionView>>> {
    Ok(Json(Collection::views(&user).await?))
}

async fn name_taken(user: &User, name: &str, except: Option<i64>) -> laravel::Result<bool> {
    let query = Collection::query().filter(Collection::user_id.eq(user.id)).filter(Collection::name.eq(name));
    Ok(query.get().await?.iter().any(|c| Some(c.id) != except))
}

pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    let body: Value = request.json()?;
    let name = clean_name(body["name"].as_str().unwrap_or_default())?;
    let kind = clean_kind(body["kind"].as_str().unwrap_or("list"))?;
    Collection::for_user(&user).await?;

    if name_taken(&user, &name, None).await? {
        inertia::flash("toast", "Ce nom existe déjà")?;
    } else {
        let position = Collection::query().filter(Collection::user_id.eq(user.id)).count().await? as i64;
        Collection::create().user(&user).name(name).kind(kind).is_favorites(false).public(false).position(position).await?;
    }

    Ok(Redirect::back())
}

/// Pour le client de bureau : 422 si le nom existe déjà, sinon la liste à jour.
pub async fn store_api(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Json<Vec<CollectionView>>> {
    let body: Value = request.json()?;
    let name = clean_name(body["name"].as_str().unwrap_or_default())?;
    let kind = clean_kind(body["kind"].as_str().unwrap_or("list"))?;
    Collection::for_user(&user).await?;
    if name_taken(&user, &name, None).await? {
        laravel::abort!(422, "Ce nom existe déjà");
    }
    let position = Collection::query().filter(Collection::user_id.eq(user.id)).count().await? as i64;
    Collection::create().user(&user).name(name).kind(kind).is_favorites(false).public(false).position(position).await?;

    Ok(Json(Collection::views(&user).await?))
}

pub async fn update(Authenticated(user): Authenticated<User>, Params(id): Params<i64>, request: Request) -> laravel::Result<Redirect> {
    let body: Value = request.json()?;
    let mut collection = Collection::find_owned(&user, id).await?;
    laravel::abort_if(collection.is_favorites, 422)?;
    let name = clean_name(body["name"].as_str().unwrap_or_default())?;

    if name_taken(&user, &name, Some(id)).await? {
        inertia::flash("toast", "Ce nom existe déjà")?;
    } else {
        collection.update().name(name).await?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let collection = Collection::find_owned(&user, id).await?;
    laravel::abort_if(collection.is_favorites, 422)?;
    collection.delete().await?;

    Ok(Redirect::back())
}

/// Replaces which collections hold a record: body `{ "collection_ids": [..] }`.
async fn assign(user: &User, id: i64, request: &Request) -> laravel::Result<Vinyl> {
    let body: Value = request.json()?;
    let ids: Vec<i64> = body["collection_ids"].as_array().map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
    let vinyl = Vinyl::find_owned(user, id).await?;
    Collection::for_user(user).await?;
    Collection::assign(user, &vinyl, &ids).await?;

    Ok(vinyl)
}

pub async fn assign_web(Authenticated(user): Authenticated<User>, Params(id): Params<i64>, request: Request) -> laravel::Result<Redirect> {
    assign(&user, id, &request).await?;

    Ok(Redirect::back())
}

pub async fn assign_api(Authenticated(user): Authenticated<User>, Params(id): Params<i64>, request: Request) -> laravel::Result<Json<VinylView>> {
    let vinyl = assign(&user, id, &request).await?;
    let ids = Collection::memberships(&user).await?.remove(&vinyl.id).unwrap_or_default();

    Ok(Json(vinyl.full(ids)))
}

