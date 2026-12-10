# Handover — Crate (state as of 2026-12-10)

Crate is a vinyl collection app with two parts:

- **Desktop app**: Tauri 2 + Vue 3, in `src/` and `src-tauri/`. It's a full-screen overlay opened with a global shortcut. It has a command palette, plays records on Spotify, and syncs with the server.
- **Multi-tenant web server**: Laravel Rust 0.3 + Inertia React, in `web/`. Accounts are by invitation only. Each user has their own collection, and records can be scanned by barcode with the phone camera. It runs at https://crate.lucienpuget.fr.

## Deployment (kiwi)
- Run this from the repo root:
  ```bash
  ssh root@kiwi 'cd /services/crate && git pull -q && cd web && docker compose up -d --build'
  ```
- After editing `/services/crate/web/.env`, run `docker compose up -d --force-recreate`. A plain `up -d` keeps the old environment, which is what made the scan button disappear.
- Secrets in kiwi `.env`: APP_KEY, DISCOGS_TOKEN, SPOTIFY_CLIENT_ID. Never commit or display them.
- The SQLite database is in the `crate_crate-storage` volume, at `app/database.sqlite`.
- Invite someone: `docker compose exec crate crate invite`, which prints the link.

## Local development
- Web: from `web/`, run `npm run dev`. It serves http://localhost:8000; the test account is test@crate.test / crate-test-password-1.
- Tests: `cargo test` in `web/`. Front-end checks: `npm run types:check && npm run build`.
- Migrations: `~/.laravel/bin/laravel migrate`. cargo is in `~/.cargo/bin`.
- Desktop:
  - `npm run tauri dev` uses the Vite dev server on localhost.
  - `npm run tauri build -- --no-bundle` builds `src-tauri/target/release/crate`. The `~/.local/share/applications/com.lucien.crate.desktop` launcher points to this release binary. The debug binary shows "Connection refused" without a dev server.
- Releases: push a `vX.Y.Z` tag to run the `.github/workflows/release.yml` workflow (tauri-action on Linux, Windows and macOS). The web Install page reads the latest GitHub release.

## Code map (web)
- `src/models/`: User (theme, api_token), Invitation, Vinyl.
- `src/actions/collection.rs`: add, update and remove logic.
- `src/support/`: shared code with the desktop (`#[path]` to `src-tauri/src/models.rs` and `discogs.rs`), plus covers.
- `src/http/handlers/`: one module per resource. API routes use a bearer token (`ApiTokens` guard).
- `resources/js/pages/`: Collection, Settings, Install, auth. Collection UI lives in `components/collection/` (Scanner with BarcodeDetector plus a ZXing WASM polyfill, Detail).
- CSS: `resources/css/app.css` is the design system with three themes (jazz, telemetry, shadcn via `:root[data-theme]`). `collection.css` holds `cx-` classes.

## Features (integrated 2026-12-10)
- **Social** (agent A): public profile `/u/{handle}` (toggle and handle in Settings), friends `/friends` and `/friends/{handle}`, "Aussi chez" on the record sheet (`Owners.tsx`), wishlist `/wishlist` with "Ajouter à mes envies" from a friend's record. A wish is removed automatically when you add the record (`wishes::fulfil` in `collection::add`).
- **Collection** (agent B):
  - user collections: Favoris is created automatically and can't be deleted; physical collections are limited to one per record (`collections` + `collection_vinyl` tables);
  - free tags;
  - Discogs import by username, with progress stored in `imports` (`laravel::task::spawn`, about 1.1 s per call; a job interrupted by a restart shows as failed);
  - CSV/JSON export (Settings);
  - `/stats` page with Discogs prices (`price_suggestions`, falling back to lowest price);
  - edition detection via `master_id` (no backfill).
- **Desktop** (agent C): listening history (`plays` table, `/api/vinyls/{id}/plays`, `Plays.tsx`, Inspector, palette command "Écoutes récentes"); auto-update (tauri-plugin-updater, version 0.2.0); the track playing shows in the tray menu and tooltip (Spotify polled every 10 s, `spawn_tray_now_playing` in `lib.rs`).
- **PWA**: `public/manifest.webmanifest` and the 192/512 icons; header padding for the notch.

## To do / not checked
- **GitHub secret:** before tagging `v0.2.0`, add the contents of `~/.tauri/crate.key` as `TAURI_SIGNING_PRIVATE_KEY`. Never commit that key.
- **Untested with a real Discogs token:** import, price refresh, and edition flags on real search results.
- **Friends page:** filtering by a friend's collections isn't done.
- **Known race:** clicking the heart and a collection at the same moment can overwrite one of the two (accepted).
- **Dev database:** contains a test user `ami@crate.test` (handle `ami-test`).
