use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{User, Vinyl};

pub const FAVORITES: &str = "Favoris";

/// A named group of records: "physical" (a crate, a shelf; a record sits in at most one) or "list" (any number).
#[model]
pub struct Collection {
    pub id: i64,
    pub user_id: u64,
    pub name: String,
    pub kind: String,
    pub is_favorites: bool,
    pub position: i64,
    pub public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[derive(Serialize)]
pub struct CollectionView {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub is_favorites: bool,
    pub public: bool,
    pub count: usize,
}

pub fn clean_name(name: &str) -> laravel::Result<String> {
    let name = name.trim();
    laravel::abort_if(name.is_empty() || name.chars().count() > 40, 422)?;
    Ok(name.to_string())
}

pub fn clean_kind(kind: &str) -> laravel::Result<&'static str> {
    match kind {
        "physical" => Ok("physical"),
        "list" => Ok("list"),
        _ => laravel::abort!(422, "kind: physical or list"),
    }
}

impl Collection {
    /// The user's collections, creating "Favoris" the first time anyone asks.
    pub async fn for_user(user: &User) -> laravel::Result<Vec<Self>> {
        let query = || Self::query().filter(Self::user_id.eq(user.id));
        if !query().filter(Self::is_favorites.eq(true)).exists().await? {
            Self::create().user(user).name(FAVORITES).kind("list").is_favorites(true).public(false).position(0i64).await?;
        }
        query().order_by(Self::is_favorites.desc()).order_by(Self::position.asc()).order_by(Self::id.asc()).get().await
    }

    pub async fn find_owned(user: &User, id: i64) -> laravel::Result<Self> {
        Self::query().filter(Self::user_id.eq(user.id)).filter(Self::id.eq(id)).first_or_fail().await
    }

    /// vinyl id -> ids of the collections holding it, for one account.
    pub async fn memberships(user: &User) -> laravel::Result<HashMap<i64, Vec<i64>>> {
        let ids: Vec<i64> = Self::query().filter(Self::user_id.eq(user.id)).get().await?.iter().map(|c| c.id).collect();
        let rows: Vec<(i64, i64)> = db::table("collection_vinyl").filter(col("collection_id").is_in(&ids)).select(["vinyl_id", "collection_id"]).get().await?;
        let mut map: HashMap<i64, Vec<i64>> = HashMap::new();
        for (vinyl, collection) in rows {
            map.entry(vinyl).or_default().push(collection);
        }
        Ok(map)
    }

    pub async fn views(user: &User) -> laravel::Result<Vec<CollectionView>> {
        let all = Self::for_user(user).await?;
        let members = Self::memberships(user).await?;
        Ok(all
            .into_iter()
            .map(|c| CollectionView {
                count: members.values().filter(|ids| ids.contains(&c.id)).count(),
                id: c.id,
                name: c.name,
                kind: c.kind,
                is_favorites: c.is_favorites,
                public: c.public,
            })
            .collect())
    }

    /// Replaces the lists a record belongs to. Rejects foreign ids and more than one physical collection.
    pub async fn assign(user: &User, vinyl: &Vinyl, ids: &[i64]) -> laravel::Result<()> {
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        let chosen: Vec<Self> = Self::query().filter(Self::user_id.eq(user.id)).filter(Self::id.is_in(&ids)).get().await?;
        laravel::abort_if(chosen.len() != ids.len(), 422)?;
        laravel::abort_if(chosen.iter().filter(|c| c.kind == "physical").count() > 1, 422)?;

        let mine: Vec<i64> = Self::query().filter(Self::user_id.eq(user.id)).get().await?.iter().map(|c| c.id).collect();
        db::table("collection_vinyl").filter(col("vinyl_id").eq(vinyl.id)).filter(col("collection_id").is_in(&mine)).delete().await?;
        for id in ids {
            db::table("collection_vinyl").insert(db::values! { collection_id: id, vinyl_id: vinyl.id }).await?;
        }
        Ok(())
    }
}
