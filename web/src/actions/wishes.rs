use std::collections::HashMap;

use crate::models::{User, Vinyl, Wish};

/// A wish is granted the moment the record joins the collection...
pub async fn fulfil(user: &User, discogs_id: i64) -> laravel::Result<()> {
    Wish::query().filter(Wish::user_id.eq(user.id)).filter(Wish::discogs_id.eq(discogs_id)).delete().await?;

    Ok(())
}

/// Other accounts owning each of these releases, as (name, handle)...
pub async fn owners(me: &User, discogs_ids: Vec<i64>) -> laravel::Result<HashMap<i64, Vec<(String, String)>>> {
    let mut found: HashMap<i64, Vec<(String, String)>> = HashMap::new();
    let vinyls = Vinyl::query().filter(Vinyl::discogs_id.is_in(&discogs_ids)).filter(Vinyl::user_id.ne(me.id)).get().await?;
    if vinyls.is_empty() {
        return Ok(found);
    }

    let ids: Vec<u64> = vinyls.iter().map(|v| v.user_id).collect();
    let mut users = HashMap::new();
    for mut user in User::query().filter(User::id.is_in(&ids)).get().await? {
        if !user.visible_to(Some(me)) {
            continue;
        }
        let handle = user.ensure_handle().await?;
        users.insert(user.id, (user.name, handle));
    }

    for v in vinyls {
        if let Some(owner) = users.get(&v.user_id) {
            found.entry(v.discogs_id).or_default().push(owner.clone());
        }
    }

    Ok(found)
}

/// What a viewer already wants (wish id, discogs id) and owns, so another account's records can show the right action...
pub async fn viewer_state(me: &User) -> laravel::Result<(Vec<serde_json::Value>, Vec<i64>)> {
    let wishes = Wish::query().filter(Wish::user_id.eq(me.id)).get().await?;
    let owned = Vinyl::owned_by(me).pluck(Vinyl::discogs_id).await?;

    Ok((wishes.iter().map(|w| serde_json::json!({ "id": w.id, "discogs_id": w.discogs_id })).collect(), owned))
}
