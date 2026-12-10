use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{Invitation, User};

pub async fn show(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Page> {
    let base = laravel::config().app.url.trim_end_matches('/').to_string();
    let invitations: Vec<_> = Invitation::query()
        .filter(Invitation::user_id.eq(user.id))
        .order_by(Invitation::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|i| serde_json::json!({ "url": format!("{base}/register/{}", i.code), "accepted": i.accepted_at.is_some() }))
        .collect();
    let handle = user.ensure_handle().await?;
    let privacy = serde_json::json!({ "visibility": user.visibility, "share_notes": user.share_notes, "share_purchase": user.share_purchase, "share_listening": user.share_listening });
    let has_token = user.api_token.is_some();

    Ok(inertia::render("Settings", props! { invitations, has_token, handle, privacy, server_url => base }))
}
