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

## In progress (2026-12-10 session)
Three Sonnet agents were working in the same tree, uncommitted at the time of writing:
- **A, social:** public profile `/u/{handle}`, friends (`/friends`, read-only friend collections, "Aussi chez"), wishlist (`/wishlist`, auto-fulfilled when a record is added), and "Ajouter à mes envies" from a friend's record.
- **B, collection:** Discogs import by username (background job with progress), master_id variants, CSV/JSON export, `/stats` page with Discogs prices, tags, and user collections (Favoris plus physical ones, `collections` + `collection_vinyl` tables).
- **C, desktop:** listening history (`plays` table, `/api/vinyls/{id}/plays`), Tauri auto-update (version 0.2.0). The signing key is at `~/.tauri/crate.key`: add it as the GitHub secret `TAURI_SIGNING_PRIVATE_KEY` before tagging v0.2.0.
- **Done and pushed:** PWA (manifest and icons). The safe-area header padding (`header.app` in `app.css`) was not yet committed.

### Remaining integration
1. Insert `Owners.tsx` and `Plays.tsx` into `components/collection/Detail.tsx`. The agents report the exact line to add.
2. Add the Stats entry to the `Layout.tsx` nav.
3. Run `cargo test`, `npm run types:check` and `npm run build`. Check for horizontal overflow at 320, 360 and 375 px and at 1280 px.
4. Commit, push, then deploy to kiwi. Migrations run automatically when the container starts (`crate migrate --force`).
5. Set the updater secret, then push the `v0.2.0` tag.
