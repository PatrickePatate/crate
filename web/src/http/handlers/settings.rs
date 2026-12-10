use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{ApiToken, Invitation, User};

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
    let tokens: Vec<_> = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .order_by(ApiToken::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|t| serde_json::json!({ "id": t.id, "name": t.name, "created_at": t.created_at, "last_used_at": t.last_used_at }))
        .collect();

    let modes = serde_json::json!({ "incognito": user.incognito, "dnd": user.dnd });

    Ok(inertia::render("Settings", props! { invitations, modes, tokens, handle, privacy, server_url => base }))
}
