use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Progress of a background job (a Discogs collection import or a price refresh) the UI polls.
#[model]
pub struct Import {
    pub id: i64,
    pub user_id: u64,
    pub kind: String,
    pub source: Option<String>,
    pub status: String,
    pub total: i64,
    pub done: i64,
    pub failed: i64,
    pub error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
