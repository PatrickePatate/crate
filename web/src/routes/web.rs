use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    api_tokens, collection, installs, covers, discogs_barcodes, discogs_releases, discogs_searches, invitations, profiles, registrations, sessions, settings,
};

pub fn routes(route: &mut Router) {
    route.get("/covers/{file}", covers::show);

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
        route.post("/invitations", invitations::store);
        route.patch("/vinyls/{id}", collection::update);
        route.delete("/vinyls/{id}", collection::destroy);
        route.get("/discogs/search", discogs_searches::show);
        route.get("/discogs/barcode/{code}", discogs_barcodes::show);
        route.get("/discogs/releases/{id}", discogs_releases::show);
        route.post("/discogs/releases/{id}", discogs_releases::store);
    });

    route.fallback(async || laravel::abort(404));
}
