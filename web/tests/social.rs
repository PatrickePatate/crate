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

    update!(owner { public: true }).await?;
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
