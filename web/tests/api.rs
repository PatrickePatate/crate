use app::http::guards::ApiTokens;
use app::models::{User, Vinyl};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn user_with_token(token: &str) -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user { api_token: ApiTokens::hash(token) }).await?;
    Ok(user)
}

#[laravel::test]
async fn the_api_needs_a_valid_token(app: Application) -> laravel::Result<()> {
    user_with_token("right-token-0123456789").await?;

    app.get("/api/vinyls").header("accept", "application/json").await.assert_unauthorized();
    app.get("/api/vinyls").token("wrong").await.assert_unauthorized();
    app.get("/api/vinyls").token("right-token-0123456789").await.assert_ok().assert_json_count(0);

    Ok(())
}

#[laravel::test]
async fn each_account_only_sees_and_changes_its_own_records(app: Application) -> laravel::Result<()> {
    let alice = user_with_token("alice-token-0123456789").await?;
    user_with_token("bruno-token-0123456789").await?;
    let theirs = create!(Vinyl::factory() { user: &alice, discogs_id: 42i64 }).await?;

    app.get("/api/vinyls").token("bruno-token-0123456789").await.assert_json_count(0);
    app.get(&format!("/api/vinyls/{}", theirs.id)).token("bruno-token-0123456789").await.assert_not_found();
    app.delete(&format!("/api/vinyls/{}", theirs.id)).token("bruno-token-0123456789").await.assert_not_found();

    // Same Discogs release in two collections is fine; twice in one is not...
    let record = json!({ "discogs_id": 42, "artist": "Miles Davis", "title": "Kind of Blue", "year": 1959, "label": null,
        "genres": ["Jazz"], "cover_path": null, "tracklist": [], "purchase_date": null, "condition": null, "notes": null });
    app.post("/api/vinyls").token("bruno-token-0123456789").json(record.clone()).await.assert_created();
    app.post("/api/vinyls").token("bruno-token-0123456789").json(record).await.assert_status(409);

    app.get("/api/vinyls").token("alice-token-0123456789").await.assert_json_count(1).assert_json_path("0.id", theirs.id);

    Ok(())
}

#[laravel::test]
async fn updates_are_partial_and_empty_strings_clear(app: Application) -> laravel::Result<()> {
    let user = user_with_token("carla-token-0123456789").await?;
    let vinyl = create!(Vinyl::factory() { user: &user, notes: "rayé", condition: "VG" }).await?;

    app.patch(&format!("/api/vinyls/{}", vinyl.id))
        .token("carla-token-0123456789")
        .json(json!({ "notes": "", "label": "Blue Note" }))
        .await
        .assert_ok()
        .assert_ok()
        .assert_json_path("label", "Blue Note")
        .assert_json_path("condition", "VG")
        .assert_json_path("notes", serde_json::Value::Null);

    assert_eq!(Vinyl::find_or_fail(vinyl.id).await?.notes, None);

    Ok(())
}

#[laravel::test]
async fn remote_cover_urls_must_come_from_discogs(app: Application) -> laravel::Result<()> {
    user_with_token("dora-token-0123456789").await?;

    app.post("/api/vinyls")
        .token("dora-token-0123456789")
        .json(json!({ "discogs_id": 7, "artist": "A", "title": "T", "year": null, "label": null, "genres": [],
            "cover_path": null, "tracklist": [], "purchase_date": null, "condition": null, "notes": null,
            "cover_url": "http://169.254.169.254/latest" }))
        .await
        .assert_bad_request();

    Ok(())
}

#[laravel::test]
async fn the_theme_follows_the_account(app: Application) -> laravel::Result<()> {
    user_with_token("emma-token-0123456789").await?;

    app.get("/api/me").token("emma-token-0123456789").await.assert_ok().assert_json_path("theme", "jazz");
    app.put("/api/me").token("emma-token-0123456789").json(json!({ "theme": "neon" })).await.assert_status(422);
    app.put("/api/me").token("emma-token-0123456789").json(json!({ "theme": "telemetry" })).await.assert_ok();
    app.get("/api/me").token("emma-token-0123456789").await.assert_json_path("theme", "telemetry");
    app.put("/api/me").token("emma-token-0123456789").json(json!({ "theme": "shadcn" })).await.assert_ok();
    app.get("/api/me").token("emma-token-0123456789").await.assert_json_path("theme", "shadcn");

    Ok(())
}

#[laravel::test]
async fn plays_are_owner_only_and_listed_newest_first(app: Application) -> laravel::Result<()> {
    let alice = user_with_token("alice-plays-0123456789").await?;
    user_with_token("bruno-plays-0123456789").await?;
    let vinyl = create!(Vinyl::factory() { user: &alice }).await?;
    let path = format!("/api/vinyls/{}/plays", vinyl.id);

    app.post(&path).token("bruno-plays-0123456789").await.assert_not_found();
    app.post(&path).token("alice-plays-0123456789").await.assert_created();
    app.post(&path).token("alice-plays-0123456789").await.assert_created();

    app.get(&path).token("alice-plays-0123456789").await.assert_ok().assert_json_path("count", 2);
    app.get(&path).token("bruno-plays-0123456789").await.assert_not_found();
    app.get("/api/plays?limit=1").token("alice-plays-0123456789").await.assert_json_count(1);
    app.get("/api/plays").token("bruno-plays-0123456789").await.assert_json_count(0);

    Ok(())
}

#[laravel::test]
async fn the_desktop_creates_collections_and_files_records(app: Application) -> laravel::Result<()> {
    let me = user_with_token("me-token-0123456789").await?;
    let record = create!(Vinyl::factory() { user: &me }).await?;
    let token = "me-token-0123456789";

    // Favoris + la nouvelle.
    app.post("/api/collections").token(token).json(json!({ "name": "Bac 1", "kind": "physical" })).await.assert_ok().assert_json_count(2);
    app.post("/api/collections").token(token).json(json!({ "name": "Bac 1", "kind": "physical" })).await.assert_unprocessable();

    let id = app.get("/api/collections").token(token).await.json()[1]["id"].as_i64().unwrap();
    app.put(&format!("/api/vinyls/{}/collections", record.id)).token(token).json(json!({ "collection_ids": [id] })).await.assert_ok().assert_json_path("collection_ids.0", id);
    app.get("/api/vinyls").token(token).await.assert_json_path("0.collection_ids.0", id);

    Ok(())
}

#[laravel::test]
async fn the_desktop_adds_a_discogs_release_as_it_sends_it(app: Application) -> laravel::Result<()> {
    user_with_token("dk-token-0123456789").await?;
    // Exactement ce que le client de bureau envoie : pochette par URL, champs perso vides.
    let body = json!({ "discogs_id": 31234567, "artist": "Eteus", "title": "not even noticed", "year": 2025, "label": "Fast At Work",
        "genres": ["Electronic"], "cover_path": null, "tracklist": [{ "position": "A1", "title": "Eteus", "duration": "" }],
        "purchase_date": null, "condition": null, "notes": null, "cover_url": null, "cover_base64": null });
    app.post("/api/vinyls").token("dk-token-0123456789").json(body).await.assert_created();

    Ok(())
}
