# Crate — ma collection de vinyles

App desktop (Linux, Windows, macOS) pour feuilleter et écouter sa collection de vinyles.
Tauri 2 (Rust) + Vue 3 (TypeScript) + Vite, SQLite en local, API Discogs et Spotify appelées côté Rust.

## Installation

Prérequis : [Rust](https://rustup.rs/) et Node.js, plus les dépendances système Tauri
(voir https://v2.tauri.app/start/prerequisites/). Sous Debian/Ubuntu :

```sh
sudo apt install build-essential libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev patchelf
```

```sh
npm install
npm run tauri dev      # fenêtre de dev avec hot-reload
npm run tauri build    # build release packagé
```

## Utilisation

Crate vit dans la barre système (icône en haut de l'écran) : pas de fenêtre au
démarrage. Le raccourci global (**Super+Alt+V** par défaut) ou l'icône → « Ouvrir Crate »
affiche l'overlay plein écran (DA reprise de cts-live) : bac à disques à gauche,
palette de commandes au centre, inspecteur du disque à droite. Aucune fenêtre
classique : tout se fait depuis la palette (recherche Discogs, état, notes, réglages).
Échap revient en arrière puis ferme ; un clic à côté ferme aussi.

- **Windows / macOS / Linux X11** : le raccourci se change dans la palette
  (« Réglages : raccourci clavier »).
- **Linux Wayland (GNOME…)** : il passe par le portail XDG GlobalShortcuts. Au premier
  lancement, le bureau demande de confirmer la touche ; pour la changer ensuite :
  Paramètres → Clavier → Raccourcis clavier → Applications.

## Configuration et secrets

Tout se règle depuis la palette ; aucun fichier à éditer.

- **Secrets** (token Discogs, refresh token Spotify) : rangés dans le trousseau du
  système (GNOME Keyring / KWallet, Keychain macOS, Credential Manager Windows).
  Ceux d'anciennes versions, restés en clair dans la config, y sont déplacés au
  démarrage. Sans trousseau disponible, ils restent dans la config (repli).
- **Le reste** (Client ID Spotify, raccourci) : `config.json` dans le dossier de
  config de l'app. En dev, un `config.local.json` à la racine du projet (voir
  `config.example.json`) est prioritaire.

### Token Discogs

1. Connecte-toi sur https://www.discogs.com
2. Va dans **Settings → Developers** (https://www.discogs.com/settings/developers)
3. Clique sur **Generate new token**, puis colle-le dans la palette (« Réglages : token Discogs »).

### Spotify (lecture, Premium requis)

Crate pilote ton appli Spotify (ordinateur, téléphone…) via Spotify Connect : le
Web Playback SDK n'est pas utilisable dans le webview Linux (pas de Widevine).

1. Crée une app sur https://developer.spotify.com/dashboard (API : **Web API**).
2. Ajoute la Redirect URI : `http://127.0.0.1:43821/callback` (le port est obligatoire :
   le dashboard refuse une adresse locale sans port).
3. Dans la palette : « Réglages : Spotify Client ID », colle le Client ID.
4. Puis « Spotify : connecter » : ton navigateur s'ouvre pour autoriser Crate
   (connexion PKCE, aucun secret stocké ; seul le refresh token est gardé dans la config).

Ensuite, sur un disque ouvert : « Écouter sur Spotify » (l'album est retrouvé
automatiquement puis mémorisé), « Écouter A1 · … » pour une piste, ou « Choisir
l'album Spotify » si la correspondance est mauvaise. Pause / suivante / précédente
sont dans la palette ; le panneau « En écoute » suit la lecture. Spotify doit être
ouvert sur au moins un appareil.

## Dans la palette

- **Ajouter** : tape un artiste/album puis « Chercher sur Discogs ». Un code-barres
  (8 à 14 chiffres, tapé ou scanné avec une douchette USB) cherche le pressage
  exact et l'ajoute directement s'il est unique.
- **Importer ma collection Discogs** : ajoute les disques de ta collection Discogs
  absents de Crate (1 disque/s, limite de l'API).
- **Disque ouvert (⏎)** : écouter sur Spotify (album ou piste, recalée par titre sur
  l'édition Spotify), ou ouvrir l'album sur YouTube, Deezer, Apple Music ou Bandcamp
  (sources dans `src/lib/sources.ts`), modifier artiste/titre/année/label/date
  d'achat/notes/état, retirer de la collection.
- **Bac** : trier par date d'ajout/artiste/année, filtrer par décennie ou genre ; la
  recherche porte aussi sur le label, l'année et les genres.
- **Statistiques**, **thème** (Jazz / Télémétrie), **lancement à l'ouverture de
  session**, réglages Discogs, Spotify et raccourci.

## Paquets

- Linux : Crate crée au besoin `~/.local/share/applications/com.lucien.crate.desktop`,
  nécessaire au portail de raccourcis GNOME/KDE sous Wayland.
- macOS : `macOSPrivateApi` est activé pour la transparence de l'overlay (incompatible
  avec une publication sur le Mac App Store).

## Serveur (collection partagée entre appareils)

`crate-server` garde la collection (base + pochettes) sur une machine à toi : VPS, NAS,
Raspberry Pi… Tes Crate de bureau s'y branchent, et son adresse ouverte dans n'importe
quel navigateur (téléphone compris) affiche la collection en lecture.

```bash
docker build -f server/Dockerfile -t crate-server .
docker run -d --name crate -p 8787:8787 -v crate-data:/data \
  -e CRATE_TOKEN="$(openssl rand -hex 24)" crate-server
docker logs crate   # le jeton n'y est pas : garde celui que tu as généré
```

Avec Traefik (réseau Docker externe, HTTPS par Traefik) : depuis `server/`,
`cp .env.example .env`, remplis `CRATE_HOST` et `CRATE_TOKEN` (et le nom du réseau,
de l'entrypoint et du certresolver s'ils diffèrent chez toi), puis
`docker compose up -d --build`. La collection vit dans le volume `crate-data`.

Sans Docker : `cargo run --release --manifest-path server/Cargo.toml` avec les variables
`CRATE_TOKEN` (obligatoire, 16 caractères min.), `CRATE_DATA` (`./data`) et
`CRATE_ADDR` (`0.0.0.0:8787`).

- **HTTPS** : le serveur parle HTTP ; mets-le derrière un reverse proxy, par exemple
  Caddy (`crate.exemple.fr { reverse_proxy localhost:8787 }`), ou garde-le sur ton
  réseau privé (Tailscale…). Le jeton passe dans chaque requête : pas de HTTP en clair
  sur Internet.
- **Brancher Crate** : palette → « Réglages : serveur Crate », adresse puis jeton. Le
  jeton va dans le trousseau. « Serveur : envoyer ma collection locale » recopie ta
  collection actuelle (pochettes comprises) ; « revenir à la collection locale » se
  débranche sans rien effacer.
- **Navigateur** : ouvre l'adresse du serveur et saisis le jeton une fois (gardé dans
  ce navigateur).
- **Scan depuis le téléphone** : « Scanner » lit le code-barres au dos d'une pochette
  (caméra sur Chrome Android ; saisie des chiffres ailleurs, Safari iPhone compris),
  affiche le pressage Discogs, puis « Ajouter à ma collection ». Nécessite
  `DISCOGS_TOKEN` dans l'environnement du serveur.
- **Sécurité** : l'API exige le jeton ; les pochettes (`/covers/…`) sont publiques
  pour pouvoir s'afficher dans une page. Le serveur ne télécharge que des pochettes
  `i.discogs.com`.

## Tests

Serveur : `cargo test --manifest-path server/Cargo.toml`.

```sh
cd src-tauri && cargo test
```

## Structure

- `src/` — front Vue 3 : vues (bac, ajout, fiche), composables, client `invoke` typé
- `src-tauri/src/` — back Rust : `db.rs` (SQLite), `discogs.rs` (API Discogs),
  `spotify.rs` (API Spotify), `commands.rs` (commandes Tauri), `covers.rs` (cache pochettes)
- Données : `crate.db` + pochettes en cache dans le dossier de données de l'app
  (`~/.local/share/com.lucien.crate` sous Linux).
