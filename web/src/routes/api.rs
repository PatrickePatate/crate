use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{collections, discogs_barcodes, discogs_releases, discogs_tokens, friends, friendships, messages, plays, presences, profiles, statuses, vinyl_spotify, vinyls};

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", profiles::show);
        route.put("/me", profiles::update);
        route.get("/vinyls", vinyls::index);
        route.post("/vinyls", vinyls::store);
        route.get("/vinyls/{id}", vinyls::show);
        route.patch("/vinyls/{id}", vinyls::update);
        route.delete("/vinyls/{id}", vinyls::destroy);
        route.put("/vinyls/{id}/spotify", vinyl_spotify::update);
        route.get("/discogs/barcode/{code}", discogs_barcodes::show);
        route.get("/discogs/releases/{id}", discogs_releases::show);
        route.get("/discogs-token", discogs_tokens::show);
        route.put("/discogs-token", discogs_tokens::update);

        // Collections
        route.get("/collections", collections::index);
        route.post("/collections", collections::store_api);
        route.put("/vinyls/{id}/collections", collections::assign_api);

        // Social
        route.get("/status", statuses::show);
        route.put("/status", statuses::update);
        route.put("/presence", presences::update);
        route.get("/friends", friends::list);
        route.get("/friend-requests", friendships::index);
        route.post("/friends/{handle}", friendships::store);
        route.delete("/friends/{handle}", friendships::destroy);
        route.get("/messages/{handle}", messages::index);
        route.post("/messages/{handle}", messages::store);

        // Listening history
        route.get("/plays", plays::index);
        route.get("/vinyls/{id}/plays", plays::show);
        route.post("/vinyls/{id}/plays", plays::store);
    });
}
