use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    collections, exports, imports, stats,
    friends, friendships, messages, statuses, my_profile, public_profiles, vinyl_owners, wishes,
    api_tokens, desktop_connections, collection, installs, plays, covers, discogs_barcodes, discogs_releases, discogs_searches, invitations, profiles, registrations, sessions, settings,
};

pub fn routes(route: &mut Router) {
    route.get("/covers/{file}", covers::show);

    // Social: public profile, friends, wishlist
    route.get("/u/{handle}", public_profiles::show);
    route.get("/avatars/{file}", my_profile::avatar);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register/{code}", registrations::create);
        route.post("/register/{code}", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", collection::index);
        route.post("/logout", sessions::destroy);
        route.get("/settings", settings::show);
        route.put("/profile", profiles::update);
        route.get("/install", installs::show);
        route.post("/api-token", api_tokens::store);
        route.delete("/api-token/{id}", api_tokens::destroy);
        route.get("/connect/desktop", desktop_connections::show);
        route.post("/connect/desktop", desktop_connections::store);
        route.post("/invitations", invitations::store);
        route.patch("/vinyls/{id}", collection::update);
        route.delete("/vinyls/{id}", collection::destroy);
        // Listening history
        route.get("/vinyls/{id}/plays", plays::show);

        // Social: friends, wishlist
        route.put("/public-profile", public_profiles::update);
        route.get("/me", my_profile::show);
        route.post("/me", my_profile::update);
        route.put("/collections/{id}/public", my_profile::shelf);
        route.put("/collections/{id}/notes/{vinyl}", my_profile::note);
        route.get("/friends", friends::index);
        route.get("/friends.json", friends::list);
        route.post("/friends/{handle}", friendships::store);
        route.delete("/friends/{handle}", friendships::destroy);
        route.get("/friends/{handle}", friends::show);
        route.get("/messages/{handle}", messages::index);
        route.post("/messages/{handle}", messages::store);
        route.put("/status", statuses::update);
        route.get("/vinyls/{id}/owners", vinyl_owners::show);
        route.get("/wishlist", wishes::index);
        route.post("/wishlist", wishes::store);
        route.delete("/wishlist/{id}", wishes::destroy);

        // Library: export, stats, Discogs import, prices, collections
        route.get("/export.csv", exports::csv);
        route.get("/export.json", exports::json);
        route.get("/stats", stats::show);
        route.post("/imports/discogs", imports::store);
        route.get("/imports/{kind}", imports::show);
        route.post("/prices/refresh", imports::refresh_prices);
        route.post("/collections", collections::store);
        route.patch("/collections/{id}", collections::update);
        route.delete("/collections/{id}", collections::destroy);
        route.put("/vinyls/{id}/collections", collections::assign_web);

        route.get("/discogs/search", discogs_searches::show);
        route.get("/discogs/barcode/{code}", discogs_barcodes::show);
        route.get("/discogs/releases/{id}", discogs_releases::show);
        route.post("/discogs/releases/{id}", discogs_releases::store);
    });

    route.fallback(async || laravel::abort(404));
}
