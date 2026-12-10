use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Play {
    pub id: i64,
    pub user_id: u64,
    pub vinyl_id: i64,
    pub played_at: Timestamp,
    pub source: String,
}
