use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Invitation {
    pub id: u64,
    pub user_id: Option<u64>,
    pub code: String,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Invitation {
    pub async fn pending(code: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::code.eq(code) & Self::accepted_at.is_null()).await
    }
}
