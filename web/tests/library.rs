use app::actions::{imports, reports};
use app::models::{Collection, DiscogsRelease, Import, Ownership, User, Vinyl, ownership};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

fn release(id: i64) -> DiscogsRelease {
    DiscogsRelease { id, artist: format!("Artiste {id}"), title: "Titre".into(), year: Some(1970), label: None, genres: vec!["Rock".into()], cover_image: None, tracklist: vec![], master_id: Some(9), country: Some("FR".into()) }
}

#[laravel::test]
async fn exports_hold_every_field_and_only_my_records(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(Vinyl::factory() { user: &me, artist: "Moi, Artiste", title: "=Formule", tags: Json(vec!["jazz".to_string()]), country: "FR", price_low: 12.5f64 }).await?;
    create!(Vinyl::factory() { user: &other, artist: "Voisin", title: "Secret" }).await?;

    app.get("/export.csv")
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_see("\"Moi, Artiste\",'=Formule")
        .assert_see("price_low")
        .assert_see(",12.5,")
        .assert_dont_see("Voisin");
    app.get("/export.json").acting_as(&me).await.assert_ok().assert_see("\"tags\"").assert_see("jazz").assert_dont_see("Voisin");
    app.get("/export.csv").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn tags_are_cleaned_when_a_record_is_updated(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let vinyl = create!(Vinyl::factory() { user: &me }).await?;

    app.patch(&format!("/vinyls/{}", vinyl.id)).acting_as(&me).json(json!({ "tags": [" Soul ", "soul", "", "Salon"] })).await.assert_redirect();
    assert_eq!(Vinyl::find_or_fail(vinyl.id).await?.tags.0, vec!["Soul".to_string(), "Salon".to_string()]);

    app.patch(&format!("/vinyls/{}", vinyl.id)).acting_as(&me).json(json!({ "tags": "a, b" })).await.assert_redirect();
    assert_eq!(Vinyl::find_or_fail(vinyl.id).await?.tags.0, vec!["a".to_string(), "b".to_string()]);

    Ok(())
}

#[test]
fn variants_are_the_same_master_under_another_release() {
    let owned = [(1, Some(10)), (2, None)];
    assert_eq!(ownership(&owned, 1, Some(10)), Some(Ownership::Exact));
    assert_eq!(ownership(&owned, 3, Some(10)), Some(Ownership::Variant));
    assert_eq!(ownership(&owned, 3, Some(11)), None);
    assert_eq!(ownership(&owned, 3, None), None);
    assert_eq!(ownership(&owned, 2, None), Some(Ownership::Exact));
}

#[laravel::test]
async fn an_import_counts_added_and_failed_releases(_app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    create!(Vinyl::factory() { user: &me, discogs_id: 1i64 }).await?;
    let pending = imports::pending_ids(&me, vec![1, 2, 3, 3, 4]).await?;
    assert_eq!(pending, vec![2, 3, 4]);

    let row = create!(Import { user: &me, kind: "collection", status: "running", total: 0i64, done: 0i64, failed: 0i64 }).await?;
    imports::import_releases(&me, row.id, pending, |id| async move { if id == 3 { Err("HTTP 404".to_string()) } else { Ok(release(id)) } }).await?;

    let row = Import::find_or_fail(row.id).await?;
    assert_eq!((row.total, row.done, row.failed), (3, 2, 1));
    let added = Vinyl::owned_by(&me).filter(Vinyl::discogs_id.eq(2i64)).first_or_fail().await?;
    assert_eq!((added.master_id, added.country.as_deref()), (Some(9), Some("FR")));

    Ok(())
}

#[laravel::test]
async fn price_refresh_stores_prices_and_the_stats_sum_them(_app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    create!(Vinyl::factory() { user: &me, discogs_id: 1i64, year: 1975i64 }).await?;
    create!(Vinyl::factory() { user: &me, discogs_id: 2i64, year: 1981i64 }).await?;
    let row = create!(Import { user: &me, kind: "prices", status: "running", total: 0i64, done: 0i64, failed: 0i64 }).await?;

    let vinyls = Vinyl::owned_by(&me).get().await?;
    imports::refresh_prices(row.id, vinyls, |id| async move { if id == 1 { Ok(Some((10.0, 20.0, "EUR".to_string()))) } else { Err("429".to_string()) } }).await?;

    let row = Import::find_or_fail(row.id).await?;
    assert_eq!((row.total, row.done, row.failed), (2, 1, 1));
    let stats = reports::stats(&Vinyl::owned_by(&me).get().await?);
    assert_eq!((stats.priced, stats.value_low, stats.value_median, stats.currency.as_deref()), (1, 10.0, 20.0, Some("EUR")));
    assert_eq!(stats.decades.iter().map(|b| b.label.as_str()).collect::<Vec<_>>(), vec!["1970", "1980"]);

    Ok(())
}

#[test]
fn only_plain_discogs_usernames_reach_the_url() {
    assert!(imports::valid_username("dj.vinyl_42-x"));
    assert!(!imports::valid_username("../users/x"));
    assert!(!imports::valid_username(""));
}

#[laravel::test]
async fn favorites_exist_from_the_start_and_cannot_be_removed(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let all = Collection::for_user(&me).await?;
    assert_eq!(all.len(), 1);
    assert!(all[0].is_favorites);

    app.delete(&format!("/collections/{}", all[0].id)).acting_as(&me).await.assert_status(422);
    app.patch(&format!("/collections/{}", all[0].id)).acting_as(&me).json(json!({ "name": "Autre" })).await.assert_status(422);
    assert_eq!(Collection::for_user(&me).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_record_has_at_most_one_physical_collection(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let vinyl = create!(Vinyl::factory() { user: &me }).await?;
    app.post("/collections").acting_as(&me).json(json!({ "name": "Bac 3", "kind": "physical" })).await.assert_redirect();
    app.post("/collections").acting_as(&me).json(json!({ "name": "Salon", "kind": "physical" })).await.assert_redirect();
    app.post("/collections").acting_as(&me).json(json!({ "name": "Soirée", "kind": "list" })).await.assert_redirect();
    let by_name = |name: &str, all: &[Collection]| all.iter().find(|c| c.name == name).unwrap().id;
    let all = Collection::for_user(&me).await?;
    let (bac, salon, soiree, fav) = (by_name("Bac 3", &all), by_name("Salon", &all), by_name("Soirée", &all), by_name("Favoris", &all));
    let url = format!("/vinyls/{}/collections", vinyl.id);

    app.put(&url).acting_as(&me).json(json!({ "collection_ids": [bac, salon] })).await.assert_status(422);
    app.put(&url).acting_as(&me).json(json!({ "collection_ids": [bac, soiree, fav] })).await.assert_redirect();
    let members = Collection::memberships(&me).await?;
    let mut ids = members[&vinyl.id].clone();
    ids.sort();
    let mut expected = vec![bac, soiree, fav];
    expected.sort();
    assert_eq!(ids, expected);

    app.put(&url).acting_as(&me).json(json!({ "collection_ids": [salon] })).await.assert_redirect();
    assert_eq!(Collection::memberships(&me).await?[&vinyl.id], vec![salon]);

    Ok(())
}

#[laravel::test]
async fn collections_are_private_to_their_owner(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mine = create!(Vinyl::factory() { user: &me }).await?;
    let theirs = Collection::for_user(&other).await?[0].id;

    app.put(&format!("/vinyls/{}/collections", mine.id)).acting_as(&me).json(json!({ "collection_ids": [theirs] })).await.assert_status(422);
    app.delete(&format!("/collections/{theirs}")).acting_as(&me).await.assert_not_found();
    app.put(&format!("/vinyls/{}/collections", mine.id)).acting_as(&other).json(json!({ "collection_ids": [] })).await.assert_not_found();

    Ok(())
}
