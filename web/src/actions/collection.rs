use base64::Engine;
use laravel::db::Json;

use crate::models::{DiscogsRelease, User, Vinyl};
use crate::support::covers;
use serde_json::Value;

use crate::support::shared::{NewVinylRecord, SortKey, VinylFilters};

/// Mirrors the desktop app's local listing so both modes behave alike...
pub async fn list(user: &User, filters: &VinylFilters) -> laravel::Result<Vec<Vinyl>> {
    let search = filters.search.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_lowercase);
    // shortcut: filters run in Rust over one account's collection, move to SQL if collections reach tens of thousands...
    let mut vinyls: Vec<Vinyl> = Vinyl::owned_by(user)
        .get()
        .await?
        .into_iter()
        .filter(|v| {
            search.as_ref().is_none_or(|s| v.artist.to_lowercase().contains(s) || v.title.to_lowercase().contains(s))
                && filters.artist.as_ref().is_none_or(|a| &v.artist == a)
                && filters.decade.is_none_or(|d| v.year.is_some_and(|y| y / 10 * 10 == d))
                && filters.genre.as_ref().is_none_or(|g| v.genres.0.contains(g))
        })
        .collect();

    match filters.sort.unwrap_or(SortKey::AddedAt) {
        SortKey::Artist => vinyls.sort_by_key(|v| (v.artist.to_lowercase(), v.title.to_lowercase())),
        SortKey::Year => vinyls.sort_by_key(|v| (v.year.is_none(), v.year, v.artist.to_lowercase())),
        SortKey::AddedAt => vinyls.sort_by(|a, b| (b.created_at, b.id).cmp(&(a.created_at, a.id))),
    }

    Ok(vinyls)
}

pub async fn add(user: &User, record: NewVinylRecord, cover_url: Option<String>, cover_base64: Option<String>) -> laravel::Result<Vinyl> {
    let taken = Vinyl::owned_by(user).filter(Vinyl::discogs_id.eq(record.discogs_id)).exists().await?;
    laravel::abort_if(taken, 409)?;

    let has_cover = if let Some(encoded) = cover_base64 {
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(encoded) else {
            laravel::abort!(400, "cover: invalid base64");
        };
        covers::write(record.discogs_id, &bytes).await.is_ok()
    } else if let Some(url) = cover_url {
        laravel::abort_unless(covers::is_allowed_url(&url), 400)?;
        // A failed cover download never blocks adding the record...
        covers::download(&url, record.discogs_id).await.inspect_err(|e| tracing::warn!("{e}")).is_ok()
    } else {
        false
    };

    let vinyl = Vinyl::create()
        .user(user)
        .discogs_id(record.discogs_id)
        .artist(record.artist)
        .title(record.title)
        .year(record.year)
        .label(record.label)
        .genres(Json(record.genres))
        .has_cover(has_cover)
        .tracklist(Json(record.tracklist))
        .purchase_date(record.purchase_date)
        .condition(record.condition)
        .notes(record.notes)
        .await?;

    Ok(vinyl)
}

pub async fn add_release(user: &User, release: DiscogsRelease) -> laravel::Result<Vinyl> {
    let record = NewVinylRecord {
        discogs_id: release.id,
        artist: release.artist,
        title: release.title,
        year: release.year,
        label: release.label,
        genres: release.genres,
        cover_path: None,
        tracklist: release.tracklist,
        purchase_date: None,
        condition: None,
        notes: None,
    };

    add(user, record, release.cover_image, None).await
}

/// An absent field stays untouched; null or an empty string clears it.
/// Takes the raw JSON object because the request layer already turns "" into null...
pub async fn update(vinyl: &mut Vinyl, changes: &serde_json::Map<String, Value>) -> laravel::Result<()> {
    let text = |field: &str| changes.get(field).map(|v| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned));

    let mut update = vinyl.update();
    if let Some(Some(v)) = text("artist") {
        update = update.artist(v);
    }
    if let Some(Some(v)) = text("title") {
        update = update.title(v);
    }
    if let Some(v) = changes.get("year").and_then(Value::as_i64) {
        update = update.year(v);
    }
    if let Some(v) = text("label") {
        update = update.label(v);
    }
    if let Some(v) = text("purchase_date") {
        update = update.purchase_date(v);
    }
    if let Some(v) = text("condition") {
        update = update.condition(v);
    }
    if let Some(v) = text("notes") {
        update = update.notes(v);
    }
    update.await?;

    Ok(())
}

pub async fn remove(vinyl: Vinyl) -> laravel::Result<()> {
    let discogs_id = vinyl.discogs_id;
    vinyl.delete().await?;

    let shared = Vinyl::query().filter(Vinyl::discogs_id.eq(discogs_id)).exists().await?;
    if !shared {
        let _ = tokio::fs::remove_file(covers::path(discogs_id)).await;
    }

    Ok(())
}

pub fn discogs() -> laravel::Result<crate::support::discogs::DiscogsClient> {
    let token = std::env::var("DISCOGS_TOKEN").unwrap_or_default();
    if token.trim().is_empty() {
        laravel::abort!(503, "DISCOGS_TOKEN is not configured on the server");
    }
    crate::support::discogs::DiscogsClient::new(&token).map_err(|e| laravel::abort_with(500, e))
}
