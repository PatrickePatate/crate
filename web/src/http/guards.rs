use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use laravel::model::update;

use crate::models::{ApiToken, User};

#[singleton]
pub struct ApiTokens;

impl ApiTokens {
    pub fn hash(token: &str) -> String {
        hex::encode(Sha256::digest(token))
    }
}

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(mut api_token) = ApiToken::first_where(ApiToken::token.eq(Self::hash(token))).await? else {
            return Ok(None);
        };
        update!(api_token { last_used_at: laravel::now() }).await?;

        User::find(api_token.user_id).await
    }
}
