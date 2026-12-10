use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

#[model]
pub struct Message {
    pub id: u64,
    pub from_user_id: u64,
    pub to_user_id: u64,
    pub body: Option<String>,
    /// {artist, title, album?, discogs_id?, cover_url?, spotify_url?, note?}
    pub recommendation: Option<Json<Value>>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Message {
    pub fn view(&self, me: u64) -> Value {
        json!({
            "id": self.id,
            "from_me": self.from_user_id == me,
            "body": self.body,
            "recommendation": self.recommendation.as_ref().map(|r| &r.0),
            "created_at": self.created_at.to_string(),
        })
    }
}
