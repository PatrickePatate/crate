# Crate — ma collection de vinyles

App desktop (Linux, Windows, macOS) pour feuilleter et écouter sa collection de vinyles.
Tauri 2 (Rust) + Vue 3 (TypeScript) + Vite, SQLite en local, API Discogs et Spotify appelées côté Rust.

![Palette et platine, thème Jazz](docs/screens/desktop-palette.jpg)

| Mur de pochettes | Thème Télémétrie |
| --- | --- |
| ![Collection en mur de pochettes](docs/screens/desktop-collection.jpg) | ![Thème Télémétrie](docs/screens/desktop-telemetry.jpg) |
| ![Thème shadcn/ui](docs/screens/desktop-shadcn.jpg) | ![Mur de pochettes, thème shadcn/ui](docs/screens/desktop-shadcn-collection.jpg) |

Le serveur (`web/`) partage la collection de chaque compte avec n'importe quel navigateur :

| Collection | Fiche | Téléphone |
| --- | --- | --- |
| ![Collection web](docs/screens/web-collection.jpg) | ![Fiche d'un disque](docs/screens/web-detail.jpg) | ![Sur téléphone](docs/screens/web-mobile.jpg) |
| ![Installer le client de bureau](docs/screens/web-install.jpg) | ![Thème Télémétrie sur le web](docs/screens/web-telemetry.jpg) | ![Thème shadcn/ui sur le web](docs/screens/web-shadcn.jpg) |
| ![Statistiques et valeur estimée](docs/screens/web-stats.jpg) | ![Collection d'un pote, filtrée par bac](docs/screens/web-friend.jpg) | |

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
affiche l'overlay plein écran : bac à disques à gauche,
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

## Serveur (comptes et collections partagés entre appareils)

`web/` est une app [Laravel Rust](https://laravel.com/rust) : chaque compte a sa
collection, consultable depuis n'importe quel navigateur (téléphone compris) et
branchable sur les Crate de bureau. L'inscription se fait sur invitation.

Avec Traefik (réseau Docker externe, HTTPS par Traefik), depuis `web/` :

```bash
cp deploy.env.example .env      # APP_KEY, APP_URL, CRATE_HOST, réseau Traefik…
docker compose up -d --build
docker compose exec crate crate invite   # lien d'inscription du premier compte
```

La base SQLite et les pochettes vivent dans le volume `crate-storage`.

- **Inviter** : page « Réglages » → « Créer un lien d'invitation ». Chaque lien crée un
  seul compte.
- **Brancher Crate** : « Réglages » de la page web → « Créer mon jeton », puis dans la
  palette « Réglages : serveur Crate », adresse puis jeton (gardé dans le trousseau).
  « Serveur : envoyer ma collection locale » recopie ta collection (pochettes comprises) ;
  « revenir à la collection locale » se débranche sans rien effacer.
- **Spotify partagé** : mets `SPOTIFY_CLIENT_ID` (une app du dashboard Spotify, redirect
  `http://127.0.0.1:43821/callback`) dans `.env` : les Crate branchés au serveur l'utilisent,
  personne d'autre n'a d'app à créer. Tant que l'app Spotify est en « Development mode »,
  ajoute chaque ami dans « User Management » (25 comptes max).
- **Thème** : choisi dans la palette ou dans « Réglages » de la page web, il suit le compte.
- **Installer le client** : page « Installer » (Windows, macOS, Linux), alimentée par les
  versions GitHub que publie `.github/workflows/release.yml` à chaque tag `v*`.
- **Scan depuis le téléphone** : « Scanner » lit le code-barres au dos d'une pochette
  (caméra sur Chrome Android ; saisie des chiffres ailleurs), affiche le pressage
  Discogs, puis « Ajouter à ma collection ». Nécessite `DISCOGS_TOKEN` dans `.env`.
- **Sécurité** : l'API (`/api/…`) exige le jeton du compte (stocké haché) ; un compte
  ne voit que sa collection. Les pochettes (`/covers/…`) sont publiques pour s'afficher
  dans une page. Le serveur ne télécharge que des pochettes `i.discogs.com`.

En local : `cd web && npm install && laravel migrate && npm run dev` (port 8000).

## Tests

Serveur : `cd web && cargo test`.

```sh
cd src-tauri && cargo test
```

## Structure

- `src/` — front Vue 3 : vues (bac, ajout, fiche), composables, client `invoke` typé
- `src-tauri/src/` — back Rust : `db.rs` (SQLite), `discogs.rs` (API Discogs),
  `spotify.rs` (API Spotify), `commands.rs` (commandes Tauri), `covers.rs` (cache pochettes)
- Données : `crate.db` + pochettes en cache dans le dossier de données de l'app
  (`~/.local/share/com.lucien.crate` sous Linux).
