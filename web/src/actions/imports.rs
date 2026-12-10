use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use laravel::task;

use crate::actions::collection;
use crate::models::{DiscogsRelease, Import, User, Vinyl};

/// Discogs allows 60 authenticated requests a minute: one call per 1.1 s stays under it.
const PACE: Duration = Duration::from_millis(1100);

static ACTIVE: Mutex<Option<HashSet<(u64, &'static str)>>> = Mutex::new(None);

/// Holds a (user, kind) slot while a background job runs; freed on drop, even after a panic.
struct Slot(u64, &'static str);

impl Slot {
    fn claim(user: &User, kind: &'static str) -> laravel::Result<Self> {
        let fresh = ACTIVE.lock().unwrap().get_or_insert_default().insert((user.id, kind));
        laravel::abort_unless(fresh, 409)?;
        Ok(Self(user.id, kind))
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        ACTIVE.lock().unwrap().get_or_insert_default().remove(&(self.0, self.1));
    }
}

fn is_active(user: &User, kind: &'static str) -> bool {
    ACTIVE.lock().unwrap().get_or_insert_default().contains(&(user.id, kind))
}

/// The newest job of a kind. A "running" row nobody is working on (server restarted) is closed as failed.
pub async fn latest(user: &User, kind: &'static str) -> laravel::Result<Option<Import>> {
    let found = Import::query().filter(Import::user_id.eq(user.id)).filter(Import::kind.eq(kind)).order_by(Import::id.desc()).first().await?;
    match found {
        Some(mut import) if import.status == "running" && !is_active(user, kind) => {
            import.update().status("failed").error("Interrompu : le serveur a redémarré.".to_string()).await?;
            Ok(Some(import))
        }
        other => Ok(other),
    }
}

async fn begin(user: &User, kind: &'static str, source: Option<String>) -> laravel::Result<Import> {
    Import::create().user(user).kind(kind).source(source).status("running").total(0i64).done(0i64).failed(0i64).await
}

async fn finish(import_id: i64, outcome: laravel::Result<()>) -> laravel::Result<()> {
    let mut import = Import::find_or_fail(import_id).await?;
    match outcome {
        Ok(()) => import.update().status("done").await?,
        Err(e) => import.update().status("failed").error(e.to_string()).await?,
    };
    Ok(())
}

/// Discogs usernames are alphanumerics, dashes, underscores and dots; the name goes into a URL path.
pub fn valid_username(name: &str) -> bool {
    (1..=64).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

pub async fn start_collection_import(user: &User, username: &str) -> laravel::Result<Import> {
    let username = username.trim().to_string();
    laravel::abort_unless(valid_username(&username), 422)?;
    let client = Arc::new(collection::discogs()?);
    let slot = Slot::claim(user, "collection")?;
    let import = begin(user, "collection", Some(username.clone())).await?;

    let (user_id, import_id) = (user.id, import.id);
    task::spawn(async move {
        let _slot = slot;
        let outcome = async {
            let user = User::find_or_fail(user_id).await?;
            let mut ids = vec![];
            for page in 1.. {
                tokio::time::sleep(PACE).await;
                let (found, pages) = client.collection_page(&username, page).await.map_err(|e| laravel::abort_with(502, e))?;
                ids.extend(found);
                if page >= pages {
                    break;
                }
            }
            let pending = pending_ids(&user, ids).await?;
            import_releases(&user, import_id, pending, |id| {
                let client = client.clone();
                async move {
                    tokio::time::sleep(PACE).await;
                    client.release(id).await.map_err(|e| e.to_string())
                }
            })
            .await
        }
        .await;
        let _ = finish(import_id, outcome).await;
    });

    Ok(import)
}

pub async fn pending_ids(user: &User, ids: Vec<i64>) -> laravel::Result<Vec<i64>> {
    let owned: HashSet<i64> = Vinyl::owned_by(user).get().await?.iter().map(|v| v.discogs_id).collect();
    let mut seen = HashSet::new();
    Ok(ids.into_iter().filter(|id| !owned.contains(id) && seen.insert(*id)).collect())
}

/// Adds each release `fetch` returns, counting progress on the import row as it goes. One failure never stops the rest.
pub async fn import_releases<F, Fut>(user: &User, import_id: i64, ids: Vec<i64>, fetch: F) -> laravel::Result<()>
where
    F: Fn(i64) -> Fut,
    Fut: Future<Output = Result<DiscogsRelease, String>>,
{
    let mut import = Import::find_or_fail(import_id).await?;
    import.update().total(ids.len() as i64).await?;
    let (mut done, mut failed) = (0i64, 0i64);
    for id in ids {
        let added = match fetch(id).await {
            Ok(release) => collection::add_release(user, release).await.is_ok(),
            Err(e) => {
                tracing::warn!("import {id}: {e}");
                false
            }
        };
        if added { done += 1 } else { failed += 1 }
        import.update().done(done).failed(failed).await?;
    }
    Ok(())
}

pub async fn start_price_refresh(user: &User) -> laravel::Result<Import> {
    let client = Arc::new(collection::discogs()?);
    let slot = Slot::claim(user, "prices")?;
    let import = begin(user, "prices", None).await?;

    let (user_id, import_id) = (user.id, import.id);
    task::spawn(async move {
        let _slot = slot;
        let outcome = async {
            let user = User::find_or_fail(user_id).await?;
            let vinyls = Vinyl::owned_by(&user).get().await?;
            refresh_prices(import_id, vinyls, |id| {
                let client = client.clone();
                async move {
                    // Suggestions need seller settings: without them Discogs refuses, so fall back to the lowest listing.
                    tokio::time::sleep(PACE).await;
                    if let Ok(Some(found)) = client.price_suggestions(id).await {
                        return Ok(Some(found));
                    }
                    tokio::time::sleep(PACE).await;
                    Ok(client.lowest_price(id).await?.map(|(low, currency)| (low, low, currency)))
                }
            })
            .await
        }
        .await;
        let _ = finish(import_id, outcome).await;
    });

    Ok(import)
}

/// `lookup` returns (low, median, currency) for a release; a record with no price is skipped, an error counts as failed.
pub async fn refresh_prices<F, Fut>(import_id: i64, vinyls: Vec<Vinyl>, lookup: F) -> laravel::Result<()>
where
    F: Fn(i64) -> Fut,
    Fut: Future<Output = Result<Option<(f64, f64, String)>, String>>,
{
    let mut import = Import::find_or_fail(import_id).await?;
    import.update().total(vinyls.len() as i64).await?;
    let (mut done, mut failed) = (0i64, 0i64);
    for mut vinyl in vinyls {
        match lookup(vinyl.discogs_id).await {
            Ok(Some((low, median, currency))) => {
                vinyl.update().price_low(low).price_median(median).price_currency(currency).priced_at(laravel::now()).await?;
                done += 1;
            }
            Ok(None) => done += 1,
            Err(e) => {
                tracing::warn!("price {}: {e}", vinyl.discogs_id);
                failed += 1;
            }
        }
        import.update().done(done).failed(failed).await?;
    }
    Ok(())
}
