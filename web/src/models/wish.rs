use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Wish {
    pub id: i64,
    pub user_id: u64,
    pub discogs_id: i64,
    pub artist: String,
    pub title: String,
    pub year: Option<i64>,
    pub cover_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
