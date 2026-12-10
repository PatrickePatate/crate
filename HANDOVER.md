# Handover — Crate (state as of 2026-12-10, night)

Crate is a vinyl collection app with two parts:

- **Desktop app** (Tauri 2 + Vue 3, `src/` and `src-tauri/`, version **0.2.0**): a full-screen overlay opened with a global shortcut (Super+Alt+V). It has a command palette, plays records on Spotify, a tray icon, and syncs with the server.
- **Multi-tenant web server** (Laravel Rust 0.3 + Inertia React 19 + TS, `web/`): https://crate.lucienpuget.fr. Accounts are by invitation only and each user has their own collection. You can scan records by barcode with the phone camera. The site installs as a PWA.

## Current state
- **Code:** everything is committed and pushed on `main`, up to `582438c`.
- **Production:** `4f1a5d6` (the big feature commit) had **not finished deploying** when this was written. kiwi was still on `2489663`, and `/stats` returned 404. Check with:
  ```bash
  ssh root@kiwi 'cd /services/crate && git log -1 --oneline'
  ```
  If needed, redeploy (see below). Migrations `2026_12_11_*` run automatically when the container starts.
- **Desktop:** the local release binary was rebuilt (`src-tauri/target/release/crate`), and the system menu launcher points to it.
- **Release:** v0.1.0 was published by GitHub Actions. v0.2.0 is not tagged yet; first set the secret (see "To do").

## Deployment (kiwi)
- Deploy from the repo root:
  ```bash
  ssh root@kiwi 'cd /services/crate && git pull -q && cd web && docker compose up -d --build'
  ```
- After editing `/services/crate/web/.env`, run `docker compose up -d --force-recreate`. A plain `up -d` keeps the old environment, which is what once hid the scan button.
- **Secrets** in kiwi `.env`: APP_KEY, DISCOGS_TOKEN, SPOTIFY_CLIENT_ID. Never commit or display them, and never commit `config.local.json`, `server/.env`, `web/.env` or `~/.tauri/crate.key`.
- **Data:** SQLite lives in the `crate_crate-storage` volume (`app/database.sqlite`), with covers in `app/covers`.
- **Invite someone:**
  ```bash
  docker compose exec crate crate invite
  ```
  It prints the link.
- **Trap:** never run `ssh kiwi 'pgrep -f "docker compose up"'`, because pgrep matches its own command line and loops forever. That is what blocked the deploys on 2026-12-10.
- **Docker image:** a multi-stage build (node 24 builds the assets, rust:1-slim builds the server, debian slim runs it). The CMD is `crate migrate --force && exec crate`.

## Local development
- **Web:** from `web/`, `npm run dev` serves http://localhost:8000.
  - Accounts: `test@crate.test` / `crate-test-password-1`, plus a "friend" `ami@crate.test` (handle `ami-test`, same password).
  - To see the Scanner button locally, set `DISCOGS_TOKEN=dummy-local` in `web/.env`. Discogs calls then fail with 503.
- **Checks:**
  - `cargo test` (33 tests: api, invitations, library, social).
  - `npm run types:check && npm run build`.
  - Migrations: `~/.laravel/bin/laravel migrate`. cargo is in `~/.cargo/bin` (add it to PATH).
- **Desktop:**
  - `npm run tauri dev` loads the interface from the Vite dev server (localhost).
  - `npm run tauri build -- --no-bundle` builds `src-tauri/target/release/crate`. The `~/.local/share/applications/com.lucien.crate.desktop` launcher points to it.
  - The debug build shows "Connection refused" without a dev server.
- **Releases:** push a `vX.Y.Z` tag to run `.github/workflows/release.yml` (tauri-action on Linux, Windows and macOS universal, with `includeUpdaterJson`). The web Install page reads the latest GitHub release.
- **Conventions:**
  - Git goes through `rtk git`.
  - Commit messages are in French and end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
  - UI text is in French.

## Code map — web (`web/`)
- `src/models/`
  - `user.rs`: theme, api_token, handle, public.
  - `invitation.rs`, `vinyl.rs`, `wish.rs`, `collection.rs`, `import.rs`, `play.rs`.
- `src/actions/`
  - `collection.rs`: add, update, remove. Partial PATCH where a missing key is untouched and null or "" clears the field.
  - `wishes.rs`: `fulfil`, owners, viewer state.
  - `imports.rs`: Discogs import and price refresh, run with `laravel::task::spawn` at about 1.1 s per call.
  - `reports.rs`: stats and export.
- `src/support/`
  - Code shared with the desktop via `#[path]`: `src-tauri/src/models.rs` and `discogs.rs`. Keep the desktop compiling (`cd src-tauri && cargo check`).
  - `covers.rs`: covers, Discogs URLs only.
- `src/http/handlers/`: one module per resource. `guards.rs` holds `ApiTokens`, the sha256 bearer token check for `/api`.
- `src/routes/web.rs` (session) and `api.rs` (bearer token). Blocks are commented by feature.
- **Tables:**
  - users (+ theme, api_token, handle, public), invitations;
  - vinyls (+ master_id, country, tags, price_*);
  - wishes, imports, collections, collection_vinyl, plays.
- **Pages** (`resources/js/pages/`):
  - Collection, Stats, Wishlist, Friends, Friend, PublicCollection, Settings, Install, Error, auth/Login, auth/Register.
- **`components/collection/`:**
  - `Scanner`: BarcodeDetector, with a lazy-loaded ZXing WASM polyfill served locally.
  - `Detail`: includes `Owners` and `Plays`.
  - `Collections`, `ImportCard`, `Progress`, `Browse` (read-only grid), `ui`, `types`.
- **CSS:**
  - `app.css`: the design system and three themes via `:root[data-theme]` (jazz, telemetry, shadcn).
  - `collection.css` (`cx-` classes), `library.css`, `social.css`.
  - Watch for horizontal overflow at 320 px: use `min-width: 0` on grid and flex children.
- **Public files:** `favicon.svg` and `.ico`, `icon-192` and `icon-512.png`, `manifest.webmanifest`.

## Code map — desktop
- **`src-tauri/src/`**
  - `lib.rs`:
    - setup and plugins (updater, process, autostart, global shortcut);
    - tray with the "now playing" line (`spawn_tray_now_playing`, Spotify polled every 10 s).
  - `commands.rs`: Tauri commands for Discogs, Spotify PKCE (client id taken from the server if none locally), server theme and plays.
  - `remote.rs`: client for the server API.
  - `spotify.rs`.
- **`src/`**
  - `components/`: `Overlay.vue` (cover backdrop with Vue `Transition` crossfade), `CommandPalette.vue`, `Inspector.vue`, `CrateStack.vue`, `NowPlaying.vue`.
  - `composables/`: `useTheme`, `useSpotify`, `usePlays`, `useUpdater`, `useCollection`.

## Features shipped this session
- **Interface:**
  - full redesign (design system, three themes, mobile bottom tab bar, sheet-style record sheet);
  - full-screen scanner with ZXing camera, working on iPhone too;
  - favicon, PWA;
  - layout fixes for small phones.
- **Social:**
  - public profile `/u/{handle}`;
  - friends `/friends`, with "Aussi chez" on the record sheet;
  - wishlist `/wishlist` with "Ajouter à mes envies" from a friend's record. A wish is removed automatically when you add the record.
- **Collection:**
  - Favoris, which can't be deleted;
  - collections, with at most one physical collection per record;
  - tags;
  - Discogs import by username;
  - CSV/JSON export;
  - `/stats` with Discogs prices;
  - detection of other editions (`master_id`).
- **Desktop:**
  - listening history (Inspector, "Écoutes récentes" palette command);
  - auto-update;
  - track playing in the tray menu and tooltip;
  - backdrop crossfade;
  - "Télémétrie" theme name (no more "cts-live").

## To do / not checked
1. **GitHub secret:** before tagging `v0.2.0`, add the contents of `~/.tauri/crate.key` as `TAURI_SIGNING_PRIVATE_KEY`. No password is needed.
2. **Production:** confirm `4f1a5d6` or later is deployed, then test `/stats`, `/friends` and `/wishlist`.
3. **Untested with a real Discogs token:** import, price refresh (`price_suggestions` needs seller settings, otherwise it falls back to the lowest price), and edition flags on real search results.
4. **Not run in the app:** the desktop tray menu, updater, and listening history. They are only type-checked or compiled.
5. **Friends page:** filtering by a friend's collections isn't done.
6. **Known race:** clicking the heart and a collection at the same moment can overwrite one of the two (accepted).
7. **README screenshots:** they show the redesign, but not the new pages (Stats, Envies, Potes).
8. **Suggested ideas not yet done:**
   - automatic SQLite backups on kiwi (priority: one disk is the only copy of everyone's data);
   - end-to-end scanner test with a fake Discogs.
