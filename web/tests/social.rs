use app::actions::wishes;
use app::models::{User, Vinyl, Wish};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

fn wish_form(discogs_id: i64) -> serde_json::Value {
    json!({ "discogs_id": discogs_id, "artist": "Miles Davis", "title": "Kind of Blue", "year": 1959, "cover_url": "/covers/7.jpg" })
}

#[laravel::test]
async fn a_private_profile_is_hidden_and_a_public_one_is_readable(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let handle = owner.ensure_handle().await?;
    create!(Vinyl::factory() { user: &owner }).await?;

    app.get(&format!("/u/{handle}")).await.assert_not_found();
    app.get("/u/personne").await.assert_not_found();

    update!(owner { visibility: "public" }).await?;
    app.get(&format!("/u/{handle}")).await.assert_ok().assert_inertia().component("PublicCollection").has("vinyls");

    Ok(())
}

#[laravel::test]
async fn friends_pages_need_an_account_but_not_a_public_flag(app: Application) -> laravel::Result<()> {
    let mut friend = User::factory().create().await?;
    let handle = friend.ensure_handle().await?;
    let me = User::factory().create().await?;

    app.get("/friends").await.assert_redirect_to("/login");
    app.get(&format!("/friends/{handle}")).await.assert_redirect_to("/login");

    app.get("/friends").acting_as(&me).await.assert_ok().assert_inertia().component("Friends");
    app.get(&format!("/friends/{handle}")).acting_as(&me).await.assert_ok().assert_inertia().component("Friend");

    Ok(())
}

#[laravel::test]
async fn wishes_are_added_and_removed_per_account(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/wishlist").json(wish_form(7)).await.assert_unauthorized();
    app.post("/wishlist").acting_as(&me).json(wish_form(7)).await.assert_redirect();
    app.post("/wishlist").acting_as(&me).json(wish_form(7)).await.assert_redirect();
    assert_eq!(Wish::query().filter(Wish::user_id.eq(me.id)).count().await?, 1);

    let wish = Wish::first_where(Wish::user_id.eq(me.id)).await?.unwrap();
    app.delete(&format!("/wishlist/{}", wish.id)).acting_as(&other).await.assert_not_found();
    assert_eq!(Wish::query().count().await?, 1);

    app.delete(&format!("/wishlist/{}", wish.id)).acting_as(&me).await.assert_redirect();
    assert_eq!(Wish::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_friends_record_can_be_wished_but_not_when_already_owned(app: Application) -> laravel::Result<()> {
    let friend = User::factory().create().await?;
    let me = User::factory().create().await?;
    let theirs = create!(Vinyl::factory() { user: &friend, discogs_id: 7i64 }).await?;
    create!(Vinyl::factory() { user: &me, discogs_id: 8i64 }).await?;

    app.post("/wishlist").acting_as(&me).json(wish_form(theirs.discogs_id)).await.assert_redirect();
    app.post("/wishlist").acting_as(&me).json(wish_form(8)).await.assert_redirect();

    assert_eq!(Wish::query().filter(Wish::user_id.eq(me.id)).count().await?, 1);
    app.get("/wishlist").acting_as(&me).await.assert_ok().assert_inertia().component("Wishlist").has("wishes");

    let mine = create!(Vinyl::factory() { user: &me, discogs_id: 7i64 }).await?;
    app.get(&format!("/vinyls/{}/owners", mine.id)).acting_as(&me).await.assert_ok().assert_json_count(1);

    Ok(())
}

#[laravel::test]
async fn fulfil_removes_only_that_wish(_app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    for (user, id) in [(&me, 1i64), (&me, 2), (&other, 1)] {
        create!(Wish { user: user, discogs_id: id, artist: "A", title: "T" }).await?;
    }

    wishes::fulfil(&me, 1).await?;

    assert_eq!(Wish::query().count().await?, 2);
    assert!(Wish::first_where(Wish::user_id.eq(me.id) & Wish::discogs_id.eq(1i64)).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn adding_a_record_fulfils_its_wish(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    create!(Wish { user: &me, discogs_id: 55i64, artist: "A", title: "T" }).await?;
    let record = json!({ "discogs_id": 55, "artist": "A", "title": "T", "year": null, "label": null,
        "genres": [], "cover_path": null, "tracklist": [], "purchase_date": null, "condition": null, "notes": null });

    app.post("/api/vinyls").acting_as(&me).json(record).await.assert_created();

    assert_eq!(Wish::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn only_public_shelves_and_their_notes_show_on_a_profile(app: Application) -> laravel::Result<()> {
    use app::models::Collection;

    let mut owner = User::factory().create().await?;
    let handle = owner.ensure_handle().await?;
    update!(owner { visibility: "public" }).await?;
    let other = User::factory().create().await?;
    let vinyl = create!(Vinyl::factory() { user: &owner }).await?;
    let shelf = Collection::create().user(&owner).name("Top").kind("list").is_favorites(false).public(false).position(1i64).await?;
    app.put(&format!("/vinyls/{}/collections", vinyl.id)).acting_as(&owner).json(json!({ "collection_ids": [shelf.id] })).await.assert_redirect();

    // Privée par défaut : rien sur le profil.
    app.get(&format!("/u/{handle}")).await.assert_ok().assert_inertia().has_count("card.shelves", 0);

    // Quelqu'un d'autre ne peut ni publier ni annoter la collection.
    app.put(&format!("/collections/{}/public", shelf.id)).acting_as(&other).json(json!({ "public": true })).await.assert_not_found();
    app.put(&format!("/collections/{}/notes/{}", shelf.id, vinyl.id)).acting_as(&other).json(json!({ "note": "pirate" })).await.assert_not_found();

    app.put(&format!("/collections/{}/public", shelf.id)).acting_as(&owner).json(json!({ "public": true })).await.assert_redirect();
    app.put(&format!("/collections/{}/notes/{}", shelf.id, vinyl.id)).acting_as(&owner).json(json!({ "note": "  Le disque de l'été  " })).await.assert_redirect();

    app.get(&format!("/u/{handle}"))
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("card.shelves", 1)
        .equals("card.shelves.0.items.0.note", "Le disque de l'été");

    Ok(())
}

#[laravel::test]
async fn avatars_only_serve_safe_file_names(app: Application) -> laravel::Result<()> {
    app.get("/avatars/..%2F..%2F.env").await.assert_not_found();
    app.get("/avatars/1-2.svg").await.assert_not_found();
    app.get("/avatars/1-2.png").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_avatar_is_uploaded_served_and_replaced_and_text_is_refused(app: Application) -> laravel::Result<()> {
    use laravel::http::client::Attachment;
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

    let me = User::factory().create().await?;

    app.post("/me").acting_as(&me).attach("avatar", Attachment::from_data("pas une image", "photo.png")).form(&[("bio", "")]).await.assert_redirect();
    assert!(User::find(me.id).await?.unwrap().avatar.is_none());

    app.post("/me").acting_as(&me).attach("avatar", Attachment::from_data(PNG, "moi.png")).form(&[("bio", "Salut")]).await.assert_redirect();
    let user = User::find(me.id).await?.unwrap();
    let file = user.avatar.clone().expect("avatar enregistré");
    assert_eq!(user.bio.as_deref(), Some("Salut"));
    app.get(&format!("/avatars/{file}")).await.assert_ok().assert_header("content-type", "image/png");

    // acting_as garde l'utilisateur tel quel : on repart de la version à jour.
    app.post("/me").acting_as(&user).form(&[("bio", "Salut"), ("remove_avatar", "1")]).await.assert_redirect();
    assert!(User::find(me.id).await?.unwrap().avatar.is_none());
    app.get(&format!("/avatars/{file}")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn visibility_decides_who_sees_a_profile(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let handle = owner.ensure_handle().await?;
    let me = User::factory().create().await?;
    let vinyl = create!(Vinyl::factory() { user: &owner }).await?;

    // friends (par défaut) : les comptes du serveur, pas les visiteurs.
    app.get(&format!("/u/{handle}")).await.assert_not_found();
    app.get(&format!("/u/{handle}")).acting_as(&me).await.assert_ok();
    app.get(&format!("/friends/{handle}")).acting_as(&me).await.assert_ok();

    update!(owner { visibility: "private" }).await?;
    app.get(&format!("/u/{handle}")).acting_as(&me).await.assert_not_found();
    app.get(&format!("/friends/{handle}")).acting_as(&me).await.assert_not_found();
    app.get("/friends").acting_as(&me).await.assert_ok().assert_inertia().has_count("friends", 0);
    // « Aussi chez » ne le trahit pas non plus.
    let mine = create!(Vinyl::factory() { user: &me, discogs_id: vinyl.discogs_id }).await?;
    app.get(&format!("/vinyls/{}/owners", mine.id)).acting_as(&me).await.assert_ok().assert_json(json!([]));
    app.get(&format!("/u/{handle}")).acting_as(&owner).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn record_details_are_shared_only_when_allowed(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let handle = owner.ensure_handle().await?;
    let me = User::factory().create().await?;
    create!(Vinyl::factory() { user: &owner, notes: "acheté pour une bouchée de pain", condition: "VG+", purchase_date: "2024-05-01" }).await?;

    app.get(&format!("/friends/{handle}"))
        .acting_as(&me)
        .await
        .assert_inertia()
        .equals("vinyls.0.notes", serde_json::Value::Null)
        .equals("vinyls.0.condition", serde_json::Value::Null)
        .equals("vinyls.0.purchase_date", serde_json::Value::Null);

    update!(owner { share_notes: true, share_purchase: true }).await?;
    app.get(&format!("/friends/{handle}"))
        .acting_as(&me)
        .await
        .assert_inertia()
        .equals("vinyls.0.notes", "acheté pour une bouchée de pain")
        .equals("vinyls.0.condition", "VG+");

    Ok(())
}

#[laravel::test]
async fn privacy_settings_are_validated_and_saved(app: Application) -> laravel::Result<()> {
    let mut me = User::factory().create().await?;
    let handle = me.ensure_handle().await?;

    app.put("/public-profile").acting_as(&me).json(json!({ "handle": handle, "visibility": "tout-le-monde" })).await.assert_unprocessable();
    assert_eq!(User::find(me.id).await?.unwrap().visibility, "friends");

    app.put("/public-profile")
        .acting_as(&me)
        .json(json!({ "handle": handle, "visibility": "private", "share_notes": true, "share_purchase": false, "share_listening": false }))
        .await
        .assert_redirect();
    let saved = User::find(me.id).await?.unwrap();
    assert_eq!((saved.visibility.as_str(), saved.share_notes, saved.share_listening), ("private", true, false));

    Ok(())
}
