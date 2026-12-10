use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ApiToken {
    pub id: u64,
    pub user_id: u64,
    /// Hash sha256 du jeton, jamais le jeton lui-même.
    pub token: String,
    pub name: Option<String>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
