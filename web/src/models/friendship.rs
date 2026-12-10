use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::User;

/// `user_id` a demandé `friend_id` ; amis une fois `accepted_at` posé.
#[model]
pub struct Friendship {
    pub id: u64,
    pub user_id: u64,
    pub friend_id: u64,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Friendship {
    /// La ligne entre deux comptes, quel que soit le sens.
    pub async fn between(a: &User, b: &User) -> laravel::Result<Option<Self>> {
        Self::first_where((Self::user_id.eq(a.id) & Self::friend_id.eq(b.id)) | (Self::user_id.eq(b.id) & Self::friend_id.eq(a.id))).await
    }

    /// none, friends, sent (j'ai demandé) ou received (il m'a demandé).
    pub fn state(&self, me: &User) -> &'static str {
        match (self.accepted_at.is_some(), self.user_id == me.id) {
            (true, _) => "friends",
            (false, true) => "sent",
            (false, false) => "received",
        }
    }
}
