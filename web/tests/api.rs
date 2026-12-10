use app::http::guards::ApiTokens;
use app::models::{ApiToken, User, Vinyl};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_with_token(token: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    add_token(&user, token).await?;
    Ok(user)
}

async fn add_token(user: &User, token: &str) -> laravel::Result<()> {
    create!(ApiToken { user_id: user.id, token: ApiTokens::hash(token) }).await?;
    Ok(())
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

#[laravel::test]
async fn one_account_can_hold_several_tokens_and_revoke_them_one_by_one(app: Application) -> laravel::Result<()> {
    let user = user_with_token("first-token-0123456789").await?;
    add_token(&user, "second-token-0123456789").await?;

    app.get("/api/vinyls").token("first-token-0123456789").await.assert_ok();
    app.get("/api/vinyls").token("second-token-0123456789").await.assert_ok();

    let first = ApiToken::first_where(ApiToken::token.eq(ApiTokens::hash("first-token-0123456789"))).await?.unwrap();
    app.delete(&format!("/api-token/{}", first.id)).acting_as(&user).await.assert_redirect();

    app.get("/api/vinyls").header("accept", "application/json").token("first-token-0123456789").await.assert_unauthorized();
    app.get("/api/vinyls").token("second-token-0123456789").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_token_cannot_be_revoked_by_someone_else(app: Application) -> laravel::Result<()> {
    let owner = user_with_token("owner-token-0123456789").await?;
    let other = User::factory().create().await?;
    let token = ApiToken::first_where(ApiToken::user_id.eq(owner.id)).await?.unwrap();

    app.delete(&format!("/api-token/{}", token.id)).acting_as(&other).await.assert_not_found();
    app.get("/api/vinyls").token("owner-token-0123456789").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_desktop_connection_only_redirects_to_loopback(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = |uri: &str| serde_json::json!({ "redirect_uri": uri, "state": "s", "name": "Portable", "approve": true });

    for bad in ["https://evil.test/cb", "http://evil.test:80/cb", "http://127.0.0.1/cb", "http://127.0.0.1@evil.test:80/cb", "http://127.0.0.1:1.evil.test:9/cb", "ftp://127.0.0.1:9/cb"] {
        app.post("/connect/desktop").json(post(bad)).acting_as(&user).await.assert_status(422);
    }
    app.get("/connect/desktop?redirect_uri=https%3A%2F%2Fevil.test%2Fcb").acting_as(&user).await.assert_status(422);
    assert_eq!(ApiToken::query().filter(ApiToken::user_id.eq(user.id)).count().await?, 0);

    app.get("/connect/desktop?redirect_uri=http%3A%2F%2F127.0.0.1%3A4000%2Fcb&state=s").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn approving_a_desktop_connection_redirects_with_a_working_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let body = serde_json::json!({ "redirect_uri": "http://localhost:4000/cb", "state": "xyz", "name": "Portable", "approve": true });

    let response = app.post("/connect/desktop").json(body).acting_as(&user).await;
    response.assert_redirect_contains("http://localhost:4000/cb?token=").assert_redirect_contains("&state=xyz");
    let location = response.header("location").unwrap().to_string();
    let token = location.split("token=").nth(1).unwrap().split('&').next().unwrap();

    app.get("/api/vinyls").token(token).await.assert_ok();
    let saved = ApiToken::first_where(ApiToken::user_id.eq(user.id)).await?.unwrap();
    assert_eq!(saved.name.as_deref(), Some("Portable"));

    Ok(())
}

#[laravel::test]
async fn denying_a_desktop_connection_creates_no_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let body = serde_json::json!({ "redirect_uri": "http://127.0.0.1:4000/cb", "state": "xyz", "approve": false });

    app.post("/connect/desktop").json(body).acting_as(&user).await.assert_redirect_to("http://127.0.0.1:4000/cb?error=access_denied&state=xyz");
    assert_eq!(ApiToken::query().filter(ApiToken::user_id.eq(user.id)).count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_desktop_connection_needs_a_login(app: Application) -> laravel::Result<()> {
    app.get("/connect/desktop?redirect_uri=http%3A%2F%2F127.0.0.1%3A4000%2Fcb").await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn the_discogs_token_is_shared_per_account_and_never_leaked(app: Application) -> laravel::Result<()> {
    user_with_token("emma-token-0123456789").await?;
    let emma = User::first_where(User::email.like("%")).await?.unwrap();
    add_token(&emma, "emma-laptop-0123456789").await?;
    user_with_token("noah-token-0123456789").await?;

    app.get("/api/discogs-token").token("emma-token-0123456789").await.assert_ok().assert_json_path("token", json!(null));
    app.put("/api/discogs-token").token("emma-token-0123456789").json(json!({ "token": " abc123 " })).await.assert_ok();
    // another device of the same account sees it; another account does not
    app.get("/api/discogs-token").token("emma-laptop-0123456789").await.assert_json_path("token", "abc123");
    app.get("/api/discogs-token").token("noah-token-0123456789").await.assert_json_path("token", json!(null));
    let stored = User::find(emma.id).await?.unwrap().discogs_token.unwrap();
    assert!(!stored.contains("abc123"), "stored encrypted");
    assert!(!app.get("/api/me").token("emma-token-0123456789").await.assert_ok().text().contains("abc123"));

    app.put("/api/discogs-token").token("emma-token-0123456789").json(json!({ "token": null })).await.assert_ok();
    app.get("/api/discogs-token").token("emma-laptop-0123456789").await.assert_json_path("token", json!(null));

    Ok(())
}
