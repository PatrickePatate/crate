use laravel::db::{Builder, Json};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Track, User};
use crate::support::shared;

#[model]
pub struct Vinyl {
    pub id: i64,
    pub user_id: u64,
    pub discogs_id: i64,
    pub artist: String,
    pub title: String,
    pub year: Option<i64>,
    pub label: Option<String>,
    pub genres: Json<Vec<String>>,
    pub has_cover: bool,
    pub tracklist: Json<Vec<Track>>,
    pub spotify_album_id: Option<String>,
    pub purchase_date: Option<String>,
    pub condition: Option<String>,
    pub notes: Option<String>,
    pub master_id: Option<i64>,
    pub country: Option<String>,
    #[default]
    pub tags: Json<Vec<String>>,
    pub price_low: Option<f64>,
    pub price_median: Option<f64>,
    pub price_currency: Option<String>,
    pub priced_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// The shared record plus the web-only fields.
#[derive(serde::Serialize)]
pub struct VinylView {
    #[serde(flatten)]
    pub base: shared::Vinyl,
    pub master_id: Option<i64>,
    pub country: Option<String>,
    pub tags: Vec<String>,
    pub price_low: Option<f64>,
    pub price_median: Option<f64>,
    pub price_currency: Option<String>,
    pub priced_at: Option<String>,
    pub collection_ids: Vec<i64>,
}

#[derive(serde::Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Ownership {
    Exact,
    Variant,
}

/// Is this release already owned, or another edition of the same Discogs master? `owned` holds (discogs_id, master_id).
pub fn ownership(owned: &[(i64, Option<i64>)], id: i64, master_id: Option<i64>) -> Option<Ownership> {
    if owned.iter().any(|(o, _)| *o == id) {
        Some(Ownership::Exact)
    } else if master_id.is_some_and(|m| owned.iter().any(|(_, om)| *om == Some(m))) {
        Some(Ownership::Variant)
    } else {
        None
    }
}

/// A Discogs result flagged with whether the account already has it (or another edition).
#[derive(serde::Serialize)]
pub struct Flagged<T> {
    #[serde(flatten)]
    pub item: T,
    pub owned: Option<Ownership>,
}

impl Vinyl {
    pub async fn flag_results(user: &User, results: Vec<shared::DiscogsSearchResult>) -> laravel::Result<Vec<Flagged<shared::DiscogsSearchResult>>> {
        let owned: Vec<(i64, Option<i64>)> = Self::owned_by(user).get().await?.iter().map(|v| (v.discogs_id, v.master_id)).collect();
        Ok(results.into_iter().map(|r| Flagged { owned: ownership(&owned, r.id, r.master_id), item: r }).collect())
    }

    pub async fn ownership_for(user: &User, id: i64, master_id: Option<i64>) -> laravel::Result<Option<Ownership>> {
        let owned: Vec<(i64, Option<i64>)> = Self::owned_by(user).get().await?.iter().map(|v| (v.discogs_id, v.master_id)).collect();
        Ok(ownership(&owned, id, master_id))
    }

    pub fn full(&self, collection_ids: Vec<i64>) -> VinylView {
        VinylView {
            base: self.public(),
            master_id: self.master_id,
            country: self.country.clone(),
            tags: self.tags.0.clone(),
            price_low: self.price_low,
            price_median: self.price_median,
            price_currency: self.price_currency.clone(),
            priced_at: self.priced_at.map(|t| t.to_string()),
            collection_ids,
        }
    }

    pub fn owned_by(user: &User) -> Builder<Self> {
        Self::query().filter(Self::user_id.eq(user.id))
    }

    pub async fn find_owned(user: &User, id: i64) -> laravel::Result<Self> {
        Self::owned_by(user).filter(Self::id.eq(id)).first_or_fail().await
    }

    /// The shape the desktop app and the web pages read.
    /// Ce qu'un autre compte voit d'un disque, selon ce que son propriétaire partage.
    pub fn shared_by(&self, owner: &User) -> shared::Vinyl {
        let mut v = self.public();
        if !owner.share_notes {
            v.notes = None;
        }
        if !owner.share_purchase {
            v.purchase_date = None;
            v.condition = None;
        }
        v
    }

    pub fn public(&self) -> shared::Vinyl {
        shared::Vinyl {
            id: self.id,
            discogs_id: self.discogs_id,
            artist: self.artist.clone(),
            title: self.title.clone(),
            year: self.year,
            label: self.label.clone(),
            genres: self.genres.0.clone(),
            cover_path: self.has_cover.then(|| format!("/covers/{}.jpg", self.discogs_id)),
            tracklist: self.tracklist.0.clone(),
            spotify_album_id: self.spotify_album_id.clone(),
            purchase_date: self.purchase_date.clone(),
            condition: self.condition.clone(),
            notes: self.notes.clone(),
            added_at: self.created_at.to_string(),
            collection_ids: Vec::new(),
        }
    }
}

#[factory(Vinyl)]
pub struct VinylFactory;

impl VinylFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Vinyl> {
        create!(Vinyl {
            user: User::factory(),
            discogs_id: fake.unique().number(1..9_999_999i64),
            artist: fake.name(),
            title: fake.words(3),
            genres: Json(vec!["Jazz".to_string()]),
            has_cover: false,
            tracklist: Json(Vec::<Track>::new()),
            tags: Json(Vec::<String>::new()),
        })
    }
}
