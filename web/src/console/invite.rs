use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::Invitation;

/// Create an invitation link (to bootstrap the first account).
#[command("invite")]
async fn invite(console: &mut Console) -> laravel::Result<()> {
    let invitation = create!(Invitation { code: laravel::str::random(32) }).await?;
    let base = laravel::config().app.url.trim_end_matches('/').to_string();

    console.line(format!("{base}/register/{}", invitation.code));

    Ok(())
}
