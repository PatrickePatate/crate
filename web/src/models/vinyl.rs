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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Vinyl {
    pub fn owned_by(user: &User) -> Builder<Self> {
        Self::query().filter(Self::user_id.eq(user.id))
    }

    pub async fn find_owned(user: &User, id: i64) -> laravel::Result<Self> {
        Self::owned_by(user).filter(Self::id.eq(id)).first_or_fail().await
    }

    /// The shape the desktop app and the web pages read.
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
        })
    }
}
