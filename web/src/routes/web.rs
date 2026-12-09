use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    api_tokens, collection, covers, discogs_barcodes, discogs_releases, invitations, registrations, sessions, settings,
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
        route.post("/api-token", api_tokens::store);
        route.post("/invitations", invitations::store);
        route.get("/discogs/barcode/{code}", discogs_barcodes::show);
        route.get("/discogs/releases/{id}", discogs_releases::show);
        route.post("/discogs/releases/{id}", discogs_releases::store);
    });

    route.fallback(async || laravel::abort(404));
}
