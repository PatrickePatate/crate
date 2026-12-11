<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { LINK_SOURCES, discogsUrl } from "../lib/sources";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type DiscogsSearchResult, type CollectionInfo, type Friend, type Play, type SocialStatus, type Settings, type SpotifyAlbum, type DeezerAlbum, type DeezerStatus, type Vinyl, type LikedTrack } from "../lib/api";
import { ago } from "../composables/usePlays";
import { checkForUpdate, installUpdate, pending as pendingUpdate } from "../composables/useUpdater";
import { useCollection } from "../composables/useCollection";
import StatsView from "./StatsView.vue";
import ChatView from "./ChatView.vue";
import { coverSrc } from "../lib/cover";
import { preview, useSelection } from "../composables/useSelection";
import { THEMES, syncThemeFromServer, theme, type Theme } from "../composables/useTheme";

import { control, hideOverlay, stopPolling, nowPlaying, refreshNowPlaying, refreshStatus, startPolling, status as spotify } from "../composables/useSpotify";

interface Item {
  id: string;
  label: string;
  /** Texte en plus du libellé pris en compte par la recherche (label, genres…). */
  keywords?: string;
  hint?: string;
  vinylId?: number;
  danger?: boolean;
  /** Miniature affichée à la place du carré (pochette Discogs). */
  thumb?: string | null;
  /** Photo ronde (potes) ; à défaut, les initiales. */
  avatar?: string;
  /** Groupe affiché en intertitre discret (Écoute, Collection, Réglages…). */
  group?: string;
  run: () => void;
}

type Mode = "commands" | "discogs" | "condition" | "confirm" | "spotifyAlbums" | "token" | "spotifyId" | "deezerCreds" | "deezerAlbums" | "field" | "stats" | "shortcut" | "wall" | "liked" | "preview" | "server" | "plays" | "update" | "collections" | "friends" | "chat" | "recoFriend" | "recoNote";

const CONDITIONS = ["Mint (M)", "Near Mint (NM)", "Very Good Plus (VG+)", "Very Good (VG)", "Good Plus (G+)", "Good (G)", "Fair (F)", "Poor (P)"];
type Field = "artist" | "title" | "year" | "label" | "purchase_date" | "notes";
const FIELDS: Record<Field, string> = {
  artist: "Artiste",
  title: "Titre",
  year: "Année",
  label: "Label",
  purchase_date: "Date d'achat",
  notes: "Notes",
};
const field = ref<Field>("notes");

const LIST_MODES: Mode[] = ["commands", "discogs", "condition", "confirm", "spotifyAlbums", "wall", "liked", "preview", "plays", "update", "friends", "recoFriend"];
const WALL_COLS = 4;
const grp = (group: string, list: Item[]): Item[] => list.map((it) => ({ ...it, group }));

const { state, active: activeCollection, load, add, update, remove, setSort, setFilter, setCollections, createCollection } = useCollection();
const { currentId, focusedId, current } = useSelection();

const query = ref("");
const active = ref(0);
const mode = ref<Mode>("commands");
const settings = ref<Settings | null>(null);
const autostart = ref(false);
const serverUrl = ref<string | null>(null);
const serverToken = ref("");
const discogsResults = ref<DiscogsSearchResult[]>([]);
const spotifyAlbums = ref<SpotifyAlbum[]>([]);
const deezerAlbums = ref<DeezerAlbum[]>([]);
const deezer = ref<DeezerStatus | null>(null);
const deezerSecret = ref("");
const friends = ref<Friend[]>([]);
const chatWith = ref<{ handle: string; name: string } | null>(null);
const recoTo = ref<Friend | null>(null);
const socialStatus = ref<SocialStatus | null>(null);
const liked = ref<LikedTrack[]>([]);
const likedError = ref<string | null>(null);
const busy = ref<string | null>(null);
const error = ref<string | null>(null);
const text = ref("");
const captured = ref("");
const input = ref<HTMLInputElement | HTMLTextAreaElement | null>(null);
const shortcutBox = ref<HTMLElement | null>(null);
const root = ref<HTMLElement | null>(null);

function setMode(m: Mode) {
  if (m !== "preview") preview.value = null;
  mode.value = m;
  query.value = "";
  captured.value = "";
  error.value = null;
  active.value = 0;
  text.value = m === "field" ? String(current.value?.[field.value] ?? "") : m === "server" ? (serverUrl.value ?? "https://") : "";
  nextTick(() => (m === "shortcut" ? shortcutBox.value : m === "stats" ? root.value : input.value)?.focus());
}

async function attempt(label: string, fn: () => Promise<void>) {
  if (busy.value) return;
  busy.value = label;
  error.value = null;
  try {
    await fn();
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = null;
  }
}

const BARCODE = /^\d{8,14}$/;

// Recherche Discogs affichée : le champ la garde, modifiable, pour la relancer autrement.
const discogsQuery = ref("");

async function searchDiscogs(q: string) {
  q = q.trim();
  setMode("discogs");
  query.value = q;
  discogsQuery.value = q;
  discogsResults.value = [];
  const barcode = BARCODE.test(q.replace(/\s/g, ""));
  await attempt(barcode ? `Code-barres ${q} sur Discogs…` : `Recherche « ${q} » sur Discogs…`, async () => {
    discogsResults.value = barcode ? await api.discogsSearchBarcode(q) : await api.discogsSearch(q);
  });
  // Un code-barres qui ne correspond qu'à un pressage : ajout direct.
  if (barcode && discogsResults.value.length === 1) openPreview(discogsResults.value[0]);
}

const importProgress = ref<string | null>(null);

function importCollection() {
  attempt("Import de ta collection Discogs…", async () => {
    const unlisten = await listen<{ done: number; total: number; current: string }>("import-progress", (e) => {
      importProgress.value = `${e.payload.done}/${e.payload.total} · ${e.payload.current}`;
      if (e.payload.done % 5 === 0) load();
    });
    try {
      const n = await api.importDiscogsCollection();
      importProgress.value = n ? `${n} disque${n > 1 ? "s" : ""} importé${n > 1 ? "s" : ""}.` : "Rien de nouveau : ta collection est à jour.";
      await load();
    } finally {
      unlisten();
    }
  });
}

/** Ouvre la fiche Discogs sans rien enregistrer : l'ajout est une action à part. */
function openPreview(r: DiscogsSearchResult) {
  attempt(`Fiche de ${r.title}…`, async () => {
    const rel = await api.discogsRelease(r.id);
    setMode("preview");
    preview.value = {
      id: -rel.id,
      discogs_id: rel.id,
      artist: rel.artist,
      title: rel.title,
      year: rel.year,
      label: rel.label,
      genres: rel.genres,
      cover_path: rel.cover_image ?? r.cover_image ?? r.thumb,
      tracklist: rel.tracklist,
      spotify_album_id: null,
      purchase_date: null,
      condition: null,
      notes: null,
      added_at: "",
    };
  });
}

function addFromDiscogs(r: { id: number; title: string }) {
  attempt(`Ajout de ${r.title}…`, async () => {
    const v = await add({ discogs_id: r.id });
    currentId.value = v.id;
    setMode("commands");
  });
}

/** Coche ou décoche une collection ; choisir un bac physique remplace l'ancien. */
function toggleCollection(v: Vinyl, c: CollectionInfo) {
  const ids = v.collection_ids ?? [];
  const next = ids.includes(c.id)
    ? ids.filter((id) => id !== c.id)
    : [...ids.filter((id) => c.kind !== "physical" || state.collections.find((x) => x.id === id)?.kind !== "physical"), c.id];
  attempt("Rangement…", () => setCollections(v.id, next));
}

function newCollection(v: Vinyl | null, name: string, kind: "physical" | "list") {
  attempt("Création…", async () => {
    const c = await createCollection(name, kind);
    query.value = "";
    if (v && c) await setCollections(v.id, [...(v.collection_ids ?? []).filter((id) => kind !== "physical" || state.collections.find((x) => x.id === id)?.kind !== "physical"), c.id]);
  });
}

function addInto(r: { id: number; title: string }, c: CollectionInfo) {
  attempt(`Ajout de ${r.title} dans ${c.name}…`, async () => {
    const v = await add({ discogs_id: r.id });
    await setCollections(v.id, [c.id]);
    currentId.value = v.id;
    setMode("commands");
  });
}

function openDiscogs(id: number) {
  attempt("Ouverture de Discogs…", async () => {
    await openUrl(discogsUrl(id));
    hideOverlay();
  });
}

function editField(f: Field) {
  field.value = f;
  setMode("field");
}

function saveField() {
  const value = text.value.trim();
  const f = field.value;
  if (f === "year") {
    const y = Number(value);
    if (!/^\d{4}$/.test(value) || y < 1900 || y > new Date().getFullYear() + 1) {
      error.value = "Année invalide (ex. 1959).";
      return;
    }
    return edit("Enregistrement…", { year: y });
  }
  if (f === "purchase_date" && value && !/^\d{4}-\d{2}-\d{2}$/.test(value)) {
    error.value = "Date attendue au format AAAA-MM-JJ.";
    return;
  }
  if ((f === "artist" || f === "title") && !value) {
    error.value = `${FIELDS[f]} ne peut pas être vide.`;
    return;
  }
  // Chaîne vide = effacer le champ (géré côté Rust).
  edit("Enregistrement…", { [f]: value });
}

function edit(label: string, patch: Parameters<typeof update>[1]) {
  const id = currentId.value;
  if (id === null) return;
  attempt(label, async () => {
    await update(id, patch);
    setMode("commands");
  });
}

function play(track: number | null = null) {
  const id = currentId.value;
  if (id === null) return;
  attempt("Lancement sur Spotify…", async () => {
    await api.spotifyPlay(id, track);
    await load(); // l'album associé a pu être enregistré
    window.setTimeout(refreshNowPlaying, 600);
  });
}

function chooseAlbum() {
  const id = currentId.value;
  if (id === null) return;
  setMode("spotifyAlbums");
  spotifyAlbums.value = [];
  attempt("Recherche sur Spotify…", async () => {
    spotifyAlbums.value = await api.spotifyFindAlbums(id);
  });
}

function openDeezer(albumId: string | null = null) {
  const id = currentId.value;
  if (id === null) return;
  attempt("Ouverture sur Deezer…", async () => {
    await api.deezerOpen(id, albumId);
    if (albumId) setMode("commands");
  });
}

function chooseDeezerAlbum() {
  const id = currentId.value;
  if (id === null) return;
  setMode("deezerAlbums");
  deezerAlbums.value = [];
  attempt("Recherche sur Deezer…", async () => {
    deezerAlbums.value = await api.deezerFindAlbums(id);
  });
}

async function refreshDeezer() {
  deezer.value = await api.deezerStatus().catch(() => null);
}

function connectDeezer() {
  attempt("Autorise Crate dans le navigateur qui vient de s'ouvrir…", async () => {
    await api.deezerConnect();
    await refreshDeezer();
  });
}

function saveDeezer() {
  attempt("Enregistrement…", async () => {
    await api.setDeezerCredentials(text.value, deezerSecret.value);
    deezerSecret.value = "";
    await refreshDeezer();
    setMode("commands");
  });
}

function connectSpotify() {
  attempt("Autorise Crate dans le navigateur qui vient de s'ouvrir…", async () => {
    await api.spotifyConnect();
    await refreshStatus();
    startPolling();
  });
}

const SORTS = { added_at: "date d'ajout", artist: "artiste", year: "année" } as const;

const sortAndFilters = computed<Item[]>(() => {
  const f = state.filters;
  const decades = [...new Set(state.all.map((v) => v.year && Math.floor(v.year / 10) * 10).filter((d): d is number => !!d))].sort();
  const genres = [...new Set(state.all.flatMap((v) => v.genres))].sort();
  const out: Item[] = (Object.keys(SORTS) as (keyof typeof SORTS)[])
    .filter((k) => k !== (f.sort ?? "added_at"))
    .map((k) => ({ id: `sort-${k}`, label: `Trier le bac par ${SORTS[k]}`, run: () => setSort(k) }));
  if (f.decade != null || f.genre != null) {
    out.unshift({
      id: "filter-clear",
      label: "Retirer les filtres",
      hint: [f.decade && `années ${String(f.decade).slice(2)}`, f.genre].filter(Boolean).join(" · "),
      run: () => setFilter({ decade: null, genre: null }),
    });
  }
  for (const d of decades) {
    if (d !== f.decade) out.push({ id: `dec-${d}`, label: `Filtrer : années ${d}`, keywords: `decennie ${String(d).slice(2)}s`, run: () => setFilter({ decade: d }) });
  }
  for (const g of genres) {
    if (g !== f.genre) out.push({ id: `genre-${g}`, label: `Filtrer : ${g}`, keywords: "genre", run: () => setFilter({ genre: g }) });
  }
  return out;
});

/** Passer de toute la collection à une collection du serveur, et inversement. */
const switchCollections = computed<Item[]>(() => {
  if (!state.collections.length) return [];
  const current = state.filters.collection ?? null;
  const kind = (c: CollectionInfo) => (c.is_favorites ? "favoris" : c.kind === "physical" ? "bac" : "liste");
  return [
    {
      id: "coll-all",
      label: `${current === null ? "● " : ""}Toute la collection`,
      hint: current === null ? `ouverte · ${state.all.length}` : `${state.all.length}`,
      keywords: "collections retour tout",
      run: () => setFilter({ collection: null }),
    },
    ...state.collections.map((c) => ({
      id: `coll-open-${c.id}`,
      label: `${c.id === current ? "● " : ""}${c.name}`,
      hint: `${c.id === current ? "ouverte · " : ""}${kind(c)} · ${c.count}`,
      keywords: "collection ouvrir",
      run: () => setFilter({ collection: c.id }),
    })),
  ];
});

async function refreshSocial() {
  socialStatus.value = serverUrl.value ? await api.getSocialStatus().catch(() => null) : null;
}

function showFriends(mode: "friends" | "recoFriend" = "friends") {
  setMode(mode);
  friends.value = [];
  attempt("Chargement des potes…", async () => {
    friends.value = await api.listFriends();
  });
}

function openChat(f: { handle: string; name: string }) {
  chatWith.value = f;
  setMode("chat");
}

function toggleMode(key: keyof SocialStatus) {
  attempt("…", async () => {
    socialStatus.value = await api.setSocialStatus({ [key]: !socialStatus.value?.[key] });
  });
}

/** Envoie le disque ouvert à un pote, avec une note facultative. */
function sendReco() {
  const v = current.value;
  const to = recoTo.value;
  if (!v || !to) return;
  attempt("Envoi…", async () => {
    await api.sendMessage(to.handle, null, {
      artist: v.artist,
      title: v.title,
      album: v.title,
      discogs_id: v.discogs_id,
      cover_url: v.cover_path?.startsWith("http") ? v.cover_path : null,
      note: text.value.trim() || null,
    });
    openChat(to);
  });
}

const recentPlays = ref<Play[]>([]);

function showPlays() {
  setMode("plays");
  recentPlays.value = [];
  attempt("Chargement des écoutes…", async () => {
    recentPlays.value = await api.recentPlays(30);
  });
}

let updatePrompted = false;

/** Cherche une mise à jour ; `quiet` : pas de message quand tout est à jour (démarrage). */
function searchUpdate(quiet: boolean) {
  const run = async () => {
    const u = await checkForUpdate();
    if (u) setMode("update");
    else if (!quiet) error.value = "Crate est à jour.";
  };
  if (quiet) run().catch(() => {});
  else attempt("Recherche de mises à jour…", run);
}

const items = computed<Item[]>(() => {
  const v = current.value;
  switch (mode.value) {
    case "friends":
    case "recoFriend":
      return [
        ...friends.value.map((f) => ({
          id: `friend-${f.handle}`,
          label: f.name,
          thumb: f.avatar_url,
          avatar: f.name.split(/\s+/).map((w) => w[0]).join("").slice(0, 2).toUpperCase(),
          hint: [f.listening && `${f.listening.artist} · ${f.listening.title}`, f.unread && `${f.unread} non lu${f.unread > 1 ? "s" : ""}`, f.dnd && "ne pas déranger"].filter(Boolean).join(" · ") || undefined,
          keywords: f.handle,
          run: () => {
            if (mode.value === "friends") return openChat(f);
            setMode("recoNote");
            recoTo.value = f;
          },
        })),
        ...(!friends.value.length && !busy.value ? [{ id: "friends-none", label: "Aucun pote pour l'instant", run: () => setMode("commands") }] : []),
      ];
    case "plays":
      return recentPlays.value.flatMap((p) => {
        const x = state.all.find((a) => a.id === p.vinyl_id);
        return x
          ? [{ id: `play-${p.id}`, label: `${x.artist} — ${x.title}`, hint: ago(p.played_at), vinylId: x.id, run: () => { currentId.value = x.id; setMode("commands"); } }]
          : [];
      });
    case "update": {
      const u = pendingUpdate.value;
      return [
        { id: "up-yes", label: `Installer Crate ${u?.version} et redémarrer`, hint: "⏎", run: () => attempt("Téléchargement de la mise à jour…", installUpdate) },
        { id: "up-no", label: "Plus tard", run: () => setMode("commands") },
      ];
    }
    case "discogs":
      return discogsResults.value.map((r) => ({
        id: `discogs-${r.id}`,
        label: r.title,
        hint: [r.year, r.format].filter(Boolean).join(" · "),
        thumb: r.thumb || r.cover_image,
        run: () => openPreview(r),
      }));
    case "preview": {
      const p = preview.value;
      if (!p) return [];
      const owned = state.all.find((x) => x.discogs_id === p.discogs_id);
      return [
        owned
          ? {
              id: "pv-open",
              label: "Déjà dans ta collection : ouvrir",
              run: () => {
                setMode("commands");
                currentId.value = owned.id;
              },
            }
          : { id: "pv-add", label: "Ajouter à ma collection", hint: "⏎", run: () => addFromDiscogs({ id: p.discogs_id, title: p.title }) },
        ...(owned
          ? []
          : state.collections.map((c) => ({
              id: `pv-into-${c.id}`,
              label: `Ajouter dans « ${c.name} »`,
              hint: c.kind === "physical" ? "bac" : undefined,
              run: () => addInto({ id: p.discogs_id, title: p.title }, c),
            }))),
        ...LINK_SOURCES.map((src) => ({
          id: `pv-src-${src.id}`,
          label: `Écouter sur ${src.name}`,
          hint: "navigateur",
          run: () => attempt(`Ouverture de ${src.name}…`, async () => openUrl(src.url(p))),
        })),
        { id: "pv-discogs", label: "Ouvrir dans Discogs", run: () => openDiscogs(p.discogs_id) },
        { id: "pv-back", label: "Retour aux résultats", hint: "Échap", run: back },
      ];
    }
    case "liked":
      return liked.value.map((t) => ({
        id: `liked-${t.uri}`,
        label: t.title,
        hint: t.artist,
        keywords: t.artist,
        thumb: t.image,
        run: () => attempt("…", () => api.spotifyPlayUri(t.uri)),
      }));
    case "wall":
      return state.vinyls.map((x) => ({
        id: `wall-${x.id}`,
        label: x.title,
        hint: x.artist,
        keywords: [x.artist, x.label, x.year, ...x.genres].filter(Boolean).join(" "),
        thumb: coverSrc(x.cover_path),
        vinylId: x.id,
        run: () => {
          currentId.value = x.id;
          setMode("commands");
        },
      }));
    case "collections": {
      if (!v) return [];
      const q = query.value.trim();
      const exists = state.collections.some((c) => c.name.toLowerCase() === q.toLowerCase());
      return [
        ...state.collections.map((c) => ({
          id: `coll-${c.id}`,
          label: `${v.collection_ids?.includes(c.id) ? "✓ " : ""}${c.name}`,
          hint: [c.kind === "physical" ? "bac" : "liste", `${c.count}`].join(" · "),
          run: () => toggleCollection(v, c),
        })),
        ...(q && !exists
          ? [
              { id: "coll-new-list", label: `Nouvelle liste « ${q} »`, hint: "⏎", run: () => newCollection(v, q, "list") },
              { id: "coll-new-bac", label: `Nouveau bac « ${q} »`, hint: "physique", run: () => newCollection(v, q, "physical") },
            ]
          : []),
        { id: "coll-back", label: "Retour au disque", hint: "Échap", run: () => setMode("commands") },
      ];
    }
    case "condition":
      return CONDITIONS.map((c) => ({
        id: `cond-${c}`,
        label: c,
        hint: v?.condition === c ? "actuel" : undefined,
        run: () => edit("Enregistrement…", { condition: c }),
      }));
    case "deezerAlbums":
      return deezerAlbums.value.map((a) => ({
        id: `dz-${a.id}`,
        label: `${a.artist} — ${a.name}`,
        hint: `${a.total_tracks} pistes`,
        run: () => openDeezer(a.id),
      }));
    case "spotifyAlbums":
      return spotifyAlbums.value.map((a) => ({
        id: `sp-${a.id}`,
        label: `${a.artist} — ${a.name}`,
        hint: [a.year, `${a.total_tracks} pistes`, v?.spotify_album_id === a.id ? "actuel" : ""].filter(Boolean).join(" · "),
        run: () =>
          attempt("Association…", async () => {
            await api.setSpotifyAlbum(currentId.value!, a.id);
            await load();
            setMode("commands");
            play();
          }),
      }));
    case "confirm":
      return [
        { id: "no", label: "Annuler", run: () => setMode("commands") },
        {
          id: "yes",
          label: `Oui, retirer « ${v?.title} » de la collection`,
          danger: true,
          run: () =>
            attempt("Suppression…", async () => {
              await remove(currentId.value!);
              currentId.value = null;
              setMode("commands");
            }),
        },
      ];
  }
  const s = settings.value;
  const sp = spotify.value;
  const np = nowPlaying.value;
  const listening: Item[] =
    v && sp?.connected
      ? [
          { id: "sp-play", label: "Écouter sur Spotify", hint: v.spotify_album_id ? "album" : "recherche auto", run: () => play() },
          ...v.tracklist.map((t, i) => ({
            id: `sp-track-${i}`,
            label: `Écouter ${t.position} · ${t.title}`,
            hint: t.duration || undefined,
            run: () => play(i),
          })),
          { id: "sp-choose", label: "Choisir l'album Spotify", hint: v.spotify_album_id ? "associé" : undefined, run: chooseAlbum },
        ]
      : v
        ? [{ id: "sp-play", label: "Écouter sur Spotify", hint: sp?.client_id_set ? "connecter Spotify d'abord" : "Client ID requis", run: sp?.client_id_set ? connectSpotify : () => setMode("spotifyId") }]
        : [];
  const transport: Item[] = np && np.source !== "system"
    ? [
        {
          id: "sp-toggle",
          label: np.is_playing ? "Pause" : "Reprendre la lecture",
          hint: np.track,
          run: () => attempt("…", () => control(np.is_playing ? "pause" : "resume")),
        },
        { id: "sp-next", label: "Piste suivante", run: () => attempt("…", () => control("next")) },
        { id: "sp-prev", label: "Piste précédente", run: () => attempt("…", () => control("previous")) },
      ]
    : [];
  const social: Item[] = serverUrl.value
    ? [
        { id: "friends", label: "Potes", hint: "qui écoute quoi", keywords: "amis messages chat", run: () => showFriends() },
        {
          id: "mode-incognito",
          label: socialStatus.value?.incognito ? "Incognito : désactiver" : "Incognito : activer",
          hint: "ne plus montrer ce que j'écoute",
          run: () => toggleMode("incognito"),
        },
        {
          id: "mode-dnd",
          label: socialStatus.value?.dnd ? "Ne pas déranger : désactiver" : "Ne pas déranger : activer",
          hint: "refuser les messages",
          run: () => toggleMode("dnd"),
        },
      ]
    : [];
  const spotifySettings: Item[] = [
    {
      id: "sp-id",
      label: "Réglages : Spotify Client ID",
      hint: sp?.own_client_id ? "perso" : sp?.client_id_set ? "celui du serveur" : "à configurer",
      run: () => setMode("spotifyId"),
    },
    sp?.connected
      ? { id: "sp-off", label: "Spotify : déconnecter", run: () => attempt("…", async () => { await api.spotifyDisconnect(); await refreshStatus(); nowPlaying.value = null; }) }
      : { id: "sp-on", label: "Spotify : connecter", hint: sp?.client_id_set ? undefined : "Client ID requis", run: connectSpotify },
  ];
  const dz = deezer.value;
  const deezerSettings: Item[] = [
    { id: "dz-id", label: "Réglages : Deezer App ID et secret", hint: dz?.app_id_set ? "configuré" : "à configurer", run: () => setMode("deezerCreds") },
    dz?.connected
      ? { id: "dz-off", label: "Deezer : déconnecter", run: () => attempt("…", async () => { await api.deezerDisconnect(); await refreshDeezer(); }) }
      : { id: "dz-on", label: "Deezer : connecter", hint: dz?.app_id_set ? undefined : "App ID requis", run: dz?.app_id_set ? connectDeezer : () => setMode("deezerCreds") },
  ];
  const contextual: Item[] = v
    ? [
        { id: "dz-open", label: "Ouvrir sur Deezer", hint: "appli ou navigateur", run: () => openDeezer() },
        { id: "dz-choose", label: "Choisir l'album Deezer", run: chooseDeezerAlbum },
        ...LINK_SOURCES.map((src) => ({
          id: `src-${src.id}`,
          label: `Écouter sur ${src.name}`,
          hint: "navigateur",
          run: () =>
            attempt(`Ouverture de ${src.name}…`, async () => {
              await openUrl(src.url(v));
              hideOverlay();
            }),
        })),
        ...(state.collections.length
          ? [
              {
                id: "collections",
                label: "Ranger dans une collection",
                hint: state.collections.filter((c) => v.collection_ids?.includes(c.id)).map((c) => c.name).join(", ") || "aucune",
                run: () => setMode("collections"),
              },
            ]
          : []),
        ...(serverUrl.value ? [{ id: "reco", label: "Recommander à un pote", keywords: "envoyer partager ami", run: () => showFriends("recoFriend") }] : []),
        { id: "discogs-open", label: "Ouvrir dans Discogs", keywords: "page release", run: () => openDiscogs(v.discogs_id) },
        { id: "condition", label: `État du disque`, hint: v.condition ?? "non renseigné", run: () => setMode("condition") },
        ...(Object.keys(FIELDS) as Field[]).map((f) => ({
          id: `edit-${f}`,
          label: `Modifier : ${FIELDS[f].toLowerCase()}`,
          hint: v[f] ? String(v[f]) : "vide",
          run: () => editField(f),
        })),
        { id: "delete", label: "Retirer de la collection", danger: true, run: () => setMode("confirm") },
      ]
    : [];
  const sources = contextual.filter((c) => c.id.startsWith("src-"));
  const deezerRecord = contextual.filter((c) => c.id.startsWith("dz-"));
  const record = contextual.filter((c) => !c.id.startsWith("src-") && !c.id.startsWith("dz-"));
  const likedItems: Item[] =
    sp?.connected && liked.value.length
      ? [{ id: "liked", label: "Accéder aux titres likés", hint: `${liked.value.length} titres`, keywords: "spotify like favori coeur", run: () => setMode("liked") }]
      : [];
  if (sp?.connected && likedError.value) {
    likedItems.push({
      id: "liked-error",
      label: "Titres likés indisponibles : reconnecter Spotify",
      hint: likedError.value.includes("403") || likedError.value.toLowerCase().includes("scope") ? "autorisation manquante" : likedError.value,
      keywords: "spotify like favori",
      run: connectSpotify,
    });
  }
  return [
    ...grp("Lecture", transport),
    ...grp("Écouter ailleurs", sources),
    ...grp("Disque", record),
    ...grp("Potes", social),
    ...grp("Collections", switchCollections.value),
    ...grp(activeCollection.value ? `Dans « ${activeCollection.value.name} »` : "Collection", [
      { id: "wall", label: "Parcourir la collection", hint: `${state.vinyls.length} pochettes`, run: () => setMode("wall") },
      ...state.vinyls.map((x) => ({
        id: `vinyl-${x.id}`,
        label: `${x.artist} — ${x.title}`,
        hint: x.year ? String(x.year) : undefined,
        keywords: [x.label, x.year, ...x.genres].filter(Boolean).join(" "),
        vinylId: x.id,
        run: () => {
          currentId.value = x.id;
          query.value = "";
        },
      })),
      { id: "plays", label: "Écoutes récentes", keywords: "historique", run: showPlays },
      { id: "stats", label: "Statistiques de la collection", hint: `${state.all.length} disques`, run: () => setMode("stats") },
    ]),
    ...grp("Spotify", [...listening, ...likedItems, ...spotifySettings]),
    ...grp("Deezer", [...deezerRecord, ...deezerSettings]),
    ...grp("Bac", sortAndFilters.value),
    ...grp("Discogs", [
      {
        id: "import",
        label: "Importer ma collection Discogs",
        hint: settings.value?.discogs_token_set ? "1 disque / s" : "token requis",
        run: importCollection,
      },
      {
        id: "token",
        label: "Réglages : token Discogs",
        hint: s?.discogs_token_set ? "configuré" : "à configurer",
        run: () => setMode("token"),
      },
    ]),
    ...grp("Réglages", [
      ...(Object.keys(THEMES) as Theme[])
        .filter((t) => t !== theme.value)
        .map((t) => ({ id: `theme-${t}`, label: `Thème : passer en ${THEMES[t]}`, hint: `actuel : ${THEMES[theme.value]}`, run: () => (theme.value = t) })),
      {
        id: "autostart",
        label: autostart.value ? "Réglages : ne plus lancer Crate à l'ouverture de session" : "Réglages : lancer Crate à l'ouverture de session",
        hint: autostart.value ? "activé" : "désactivé",
        run: () =>
          attempt("…", async () => {
            await api.setAutostart(!autostart.value);
            autostart.value = await api.getAutostart();
          }),
      },
      { id: "update", label: "Mettre à jour", hint: pendingUpdate.value ? `${pendingUpdate.value.version} disponible` : undefined, run: () => searchUpdate(false) },
      { id: "shortcut", label: "Réglages : raccourci clavier", hint: s?.shortcut ?? undefined, run: () => setMode("shortcut") },
    ]),
    ...grp("Serveur", [
      { id: "server", label: "Réglages : serveur Crate", hint: serverUrl.value ?? "collection locale", run: () => setMode("server") },
      ...(serverUrl.value
        ? [
            { id: "server-push", label: "Serveur : envoyer ma collection locale", hint: "pochettes comprises", run: pushToServer },
            {
              id: "server-off",
              label: "Serveur : revenir à la collection locale",
              run: () =>
                attempt("…", async () => {
                  await api.disconnectServer();
                  await refreshSettings();
                  await load();
                }),
            },
          ]
        : []),
    ]),
  ];
});

const filtered = computed(() => {
  // En mode Discogs, le texte est une nouvelle recherche, pas un filtre local.
  const words = mode.value === "discogs" ? [] : query.value.toLowerCase().split(/\s+/).filter(Boolean);
  const list = items.value
    .filter((c) => {
      const hay = `${c.label} ${c.keywords ?? ""}`.toLowerCase();
      return words.every((w) => hay.includes(w));
    })
    .slice(0, 80);
  const q = query.value.trim();
  if (mode.value === "commands" && q) {
    // Douchette USB : elle tape le code puis ⏎, donc le code-barres passe en premier.
    if (BARCODE.test(q.replace(/\s/g, ""))) {
      list.unshift({ id: "discogs-barcode", label: `Code-barres ${q} : chercher sur Discogs`, hint: "⏎", group: "Discogs", run: () => searchDiscogs(q) });
    } else {
      list.push({ id: "discogs-search", label: `Chercher « ${q} » sur Discogs`, hint: "⏎", group: "Discogs", run: () => searchDiscogs(q) });
    }
  }
  if (mode.value === "discogs" && q && q !== discogsQuery.value) {
    list.unshift({ id: "discogs-refine", label: `Rechercher « ${q} » sur Discogs`, hint: "⏎", run: () => searchDiscogs(q) });
  }
  return list;
});

// Entrer dans un disque change la liste sans changer de mode : on repart du premier élément.
watch([query, mode, currentId], () => (active.value = 0));
// La liste suit la sélection au clavier.
watch(active, () =>
  nextTick(() => document.getElementById(`cmd-${filtered.value[active.value]?.id}`)?.scrollIntoView({ block: "nearest" })),
);
// Le bac et l'inspecteur suivent le disque sous le curseur.
watch(
  () => filtered.value[active.value]?.vinylId,
  (id) => (focusedId.value = id ?? null),
);

const placeholder = computed(() => {
  if (mode.value === "discogs") return "Modifie la recherche puis ⏎ pour relancer Discogs…";
  if (mode.value === "condition") return "État du disque…";
  if (mode.value === "preview") return preview.value ? `${preview.value.artist} — ${preview.value.title} · pas encore dans ta collection` : "";
  if (mode.value === "wall") return "Filtrer par artiste, titre, label, année, genre…";
  if (mode.value === "liked") return "Filtrer par titre ou artiste…";
  if (mode.value === "confirm") return "Confirmer ?";
  if (mode.value === "deezerAlbums") return "Filtrer les albums Deezer…";
  if (mode.value === "spotifyAlbums") return "Filtrer les albums Spotify…";
  if (mode.value === "friends") return "Choisir un pote…";
  if (mode.value === "recoFriend") return "Recommander à qui ?";
  if (mode.value === "collections") return "Choisir une collection, ou taper un nom pour en créer une…";
  return current.value ? `${current.value.artist} — ${current.value.title} · action ou autre disque…` : "Disque, commande ou recherche Discogs…";
});

const panelTitle = computed(
  () =>
    ({
      commands: current.value ? "Disque ouvert" : "Palette",
      discogs: "Discogs / Résultats",
      condition: "État",
      confirm: "Confirmation",
      spotifyAlbums: "Spotify / Albums",
      collections: "Disque / Collections",
      spotifyId: "Réglages / Spotify",
      deezerCreds: "Réglages / Deezer",
      deezerAlbums: "Deezer / Albums",
      token: "Réglages / Discogs",
      field: FIELDS[field.value],
      stats: "Statistiques",
      wall: "Collection",
      liked: "Spotify / Titres likés",
      preview: "Discogs / Aperçu",
      server: "Réglages / Serveur",
      shortcut: "Réglages / Raccourci",
      plays: "Écoutes récentes",
      update: "Mise à jour",
      friends: "Potes",
      recoFriend: "Recommander / Pote",
      recoNote: "Recommander / Note",
      chat: chatWith.value ? `Potes / ${chatWith.value.name}` : "Potes",
    })[mode.value],
);

function back() {
  if (mode.value === "preview") {
    setMode("discogs");
    query.value = discogsQuery.value;
  } else if (mode.value !== "commands") setMode("commands");
  else if (query.value) query.value = "";
  else if (currentId.value !== null) currentId.value = null;
  else hideOverlay();
}

function onKey(e: KeyboardEvent) {
  if (mode.value === "shortcut") return;
  if (mode.value === "stats" && e.key !== "Escape") return;
  if (e.key === "Escape") {
    e.preventDefault();
    back();
  } else if (mode.value === "token") {
    if (e.key === "Enter") saveToken();
  } else if (mode.value === "spotifyId") {
    if (e.key === "Enter") saveSpotifyId();
  } else if (mode.value === "deezerCreds") {
    if (e.key === "Enter") saveDeezer();
  } else if (mode.value === "server") {
    if (e.key === "Enter") saveServer();
  } else if (mode.value === "chat") {
    // La saisie et l'envoi (⏎) sont gérés par ChatView.
  } else if (mode.value === "recoNote") {
    if (e.key === "Enter") sendReco();
  } else if (mode.value === "field") {
    // Les notes sont multilignes : Ctrl+⏎ ; les autres champs : ⏎.
    if (e.key === "Enter" && (field.value !== "notes" || e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      saveField();
    }
  } else if (e.key === "ArrowDown" || e.key === "ArrowUp" || (mode.value === "wall" && (e.key === "ArrowRight" || e.key === "ArrowLeft"))) {
    // Grille : ←→ d'une pochette, ↑↓ d'une rangée. Liste : ↑↓ d'une ligne.
    e.preventDefault();
    const step = { ArrowDown: 1, ArrowUp: -1, ArrowRight: 1, ArrowLeft: -1 }[e.key]! * (mode.value === "wall" && e.key.match(/Up|Down/) ? WALL_COLS : 1);
    active.value = Math.max(0, Math.min(active.value + step, filtered.value.length - 1));
  } else if (e.key === "Enter") {
    e.preventDefault();
    filtered.value[active.value]?.run();
  }
}

function saveToken() {
  if (!text.value.trim()) return;
  attempt("Vérification auprès de Discogs…", async () => {
    await api.setDiscogsToken(text.value);
    await refreshSettings();
    setMode("commands");
  });
}

function saveSpotifyId() {
  // Champ vide = retire ton Client ID (retour à celui du serveur, s'il y en a un).
  attempt("Enregistrement…", async () => {
    await api.setSpotifyClientId(text.value);
    await refreshStatus();
    setMode("commands");
  });
}

/** Construit un accélérateur Tauri ("Ctrl+Alt+V") à partir d'une frappe. */
function onShortcutKey(e: KeyboardEvent) {
  e.preventDefault();
  if (e.key === "Escape" && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) return setMode("commands");
  if (e.key === "Enter" && captured.value) return saveShortcut();
  if (["Control", "Alt", "Shift", "Meta", "Super", "OS"].includes(e.key)) return;
  const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(Boolean);
  if (!mods.length) {
    error.value = "Ajoute au moins une touche de modification (Ctrl, Alt, Super…).";
    return;
  }
  const key = e.code.startsWith("Key") ? e.code.slice(3) : e.code.startsWith("Digit") ? e.code.slice(5) : e.code;
  captured.value = [...mods, key].join("+");
  error.value = null;
}

function saveShortcut() {
  attempt("Enregistrement du raccourci…", async () => {
    await api.setShortcut(captured.value);
    await refreshSettings();
    setMode("commands");
  });
}

async function refreshSettings() {
  settings.value = await api.getSettings().catch(() => null);
  autostart.value = await api.getAutostart().catch(() => false);
  serverUrl.value = (await api.getServer().catch(() => null))?.url ?? null;
  void refreshSocial();
}

function saveServer() {
  if (!text.value.trim()) return;
  // Sans jeton : le navigateur s'ouvre et le serveur en délivre un après autorisation.
  const manual = serverToken.value.trim();
  attempt(manual ? "Connexion au serveur Crate…" : "Autorise Crate dans ton navigateur…", async () => {
    await (manual ? api.setServer(text.value, manual) : api.remoteConnect(text.value));
    void syncThemeFromServer();
    serverToken.value = "";
    await refreshSettings();
    await load();
    setMode("commands");
  });
}

function pushToServer() {
  attempt("Envoi de ta collection locale au serveur…", async () => {
    const unlisten = await listen<{ done: number; total: number; current: string }>("import-progress", (e) => {
      importProgress.value = `${e.payload.done}/${e.payload.total} · ${e.payload.current}`;
    });
    try {
      const n = await api.pushLocalToServer();
      importProgress.value = n ? `${n} disque${n > 1 ? "s" : ""} envoyé${n > 1 ? "s" : ""} au serveur.` : "Le serveur a déjà toute ta collection locale.";
      await load();
    } finally {
      unlisten();
    }
  });
}

function reset() {
  currentId.value = null;
  setMode("commands");
  load();
  refreshSettings();
  refreshStatus().then(startPolling);
  void refreshDeezer();
  api
    .spotifyLiked()
    .then((l) => ((liked.value = l), (likedError.value = null)))
    .catch((e) => (likedError.value = String(e)));
  if (pendingUpdate.value && !updatePrompted) {
    updatePrompted = true;
    setMode("update");
  }
}

onMounted(() => {
  reset();
  searchUpdate(true);
  listen("palette-shown", reset);
  // Depuis le menu de la barre système : ouvre la discussion avec ce pote.
  listen<string>("open-chat", async (e) => {
    const f = (await api.listFriends().catch(() => [])).find((x) => x.handle === e.payload);
    openChat(f ?? { handle: e.payload, name: e.payload });
  });
  listen("overlay-hidden", stopPolling);
  // L'overlay se cache dès qu'une autre fenêtre prend le focus.
  getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (!focused) hideOverlay();
  });
});
</script>

<template>
  <section ref="root" tabindex="-1" class="panel palette" role="dialog" aria-label="Palette de commandes Crate" @keydown="onKey">
    <header class="panel-head">
      <span class="panel-title">{{ panelTitle }}</span>
      <span class="meta">{{ busy ? "…" : mode === "commands" ? `${filtered.length} entrées` : "Échap ← retour" }}</span>
    </header>

    <template v-if="LIST_MODES.includes(mode)">
      <div class="prompt">
        <span class="caret">›</span>
        <input
          ref="input"
          v-model="query"
          :placeholder="placeholder"
          role="combobox"
          aria-controls="palette-list"
          aria-expanded="true"
          :aria-activedescendant="filtered[active] ? `cmd-${filtered[active].id}` : undefined"
          spellcheck="false"
        />
      </div>
      <div class="hatch thin" />
      <ul v-if="mode === 'wall'" id="palette-list" role="listbox" class="wall">
        <li
          v-for="(c, i) in filtered"
          :id="`cmd-${c.id}`"
          :key="c.id"
          role="option"
          :aria-selected="i === active"
          :aria-label="`${c.hint} — ${c.label}`"
          :class="{ active: i === active }"
          @mousemove="active = i"
          @click="c.run()"
        >
          <img v-if="c.thumb" :src="c.thumb" alt="" loading="lazy" />
          <span v-else class="blank" />
          <span class="cap">{{ c.label }}</span>
          <span class="cap sub">{{ c.hint }}</span>
        </li>
        <li v-if="!filtered.length" class="empty">Aucun disque</li>
      </ul>
      <ul v-else id="palette-list" role="listbox">
        <template v-for="(c, i) in filtered" :key="c.id">
          <li v-if="c.group && c.group !== filtered[i - 1]?.group" class="group" role="presentation">{{ c.group }}</li>
          <li
            :id="`cmd-${c.id}`"
            role="option"
            :aria-selected="i === active"
            :class="{ active: i === active, danger: c.danger }"
            @mousemove="active = i"
            @click="c.run()"
          >
          <img v-if="c.thumb" class="thumb" :class="{ avatar: c.avatar }" :src="c.thumb" alt="" loading="lazy" referrerpolicy="no-referrer" />
          <span v-else-if="c.avatar" class="thumb avatar initials" aria-hidden="true">{{ c.avatar }}</span>
          <span v-else-if="mode === 'discogs'" class="thumb" />
          <span v-else class="sq">■</span>
          <span class="lbl">{{ c.label }}</span>
          <span v-if="c.hint" class="hint">{{ c.hint }}</span>
          </li>
        </template>
        <li v-if="!filtered.length && !busy" class="empty">Aucun résultat</li>
      </ul>
    </template>

    <template v-else-if="mode === 'token'">
      <div class="prompt">
        <span class="caret">›</span>
        <input
          ref="input"
          v-model="text"
          type="password"
          autocomplete="off"
          placeholder="Colle ton token Discogs puis ⏎"
          aria-label="Token Discogs"
          :disabled="!!busy"
        />
      </div>
      <p class="help">Génère-le sur discogs.com → Settings → Developers.</p>
      <p v-if="settings?.discogs_token_set" class="help">Un token est déjà enregistré : celui-ci le remplacera.</p>
    </template>

    <template v-else-if="mode === 'spotifyId'">
      <div class="prompt">
        <span class="caret">›</span>
        <input ref="input" v-model="text" autocomplete="off" spellcheck="false" placeholder="Client ID de ton app Spotify puis ⏎ (vide : retirer le tien)" aria-label="Client ID Spotify" :disabled="!!busy" />
      </div>
      <p class="help">
        Crée une app sur developer.spotify.com/dashboard (API : Web API), ajoute la Redirect URI
        <strong>{{ spotify?.redirect_uri ?? "http://127.0.0.1:43821/callback" }}</strong>, puis copie son Client ID.
        Le tien prime sur celui éventuellement partagé par le serveur ; changer d'ID te déconnecte de Spotify.
      </p>
    </template>

    <template v-else-if="mode === 'deezerCreds'">
      <div class="prompt">
        <span class="caret">›</span>
        <input ref="input" v-model="text" autocomplete="off" spellcheck="false" placeholder="App ID de ton app Deezer" aria-label="App ID Deezer" :disabled="!!busy" />
      </div>
      <div class="prompt">
        <span class="caret">›</span>
        <input v-model="deezerSecret" type="password" autocomplete="off" placeholder="Secret (⏎ pour enregistrer ; les deux vides : retirer)" aria-label="Secret Deezer" :disabled="!!busy" />
      </div>
      <p class="help">
        Crée une app sur developers.deezer.com → My Apps, avec la Redirect URL
        <strong>{{ deezer?.redirect_uri ?? "http://127.0.0.1:43822/callback" }}</strong>. Deezer exige le secret : il reste dans le trousseau de ce poste.
      </p>
    </template>

    <template v-else-if="mode === 'server'">
      <div class="prompt">
        <span class="caret">›</span>
        <input ref="input" v-model="text" autocomplete="off" spellcheck="false" placeholder="https://crate.exemple.fr" aria-label="Adresse du serveur Crate" :disabled="!!busy" />
      </div>
      <div class="prompt">
        <span class="caret">›</span>
        <input v-model="serverToken" type="password" autocomplete="off" placeholder="Jeton (facultatif : sans jeton, ⏎ ouvre le navigateur)" aria-label="Jeton du serveur Crate" :disabled="!!busy" />
      </div>
      <p class="help">
        Avec un serveur, ta collection vit sur lui et se partage entre tes Crate et n'importe quel navigateur (ouvre son adresse).
        La collection locale reste intacte : « Serveur : envoyer ma collection locale » la recopie.
      </p>
    </template>

    <ChatView v-else-if="mode === 'chat' && chatWith" :key="chatWith.handle" :handle="chatWith.handle" :name="chatWith.name" />

    <template v-else-if="mode === 'recoNote'">
      <div class="prompt">
        <span class="caret">›</span>
        <input ref="input" v-model="text" autocomplete="off" :placeholder="`Un mot pour ${recoTo?.name ?? ''} (facultatif), puis ⏎`" aria-label="Note de recommandation" :disabled="!!busy" />
      </div>
      <p class="help">{{ current?.artist }} — {{ current?.title }} sera envoyé à {{ recoTo?.name }}.</p>
    </template>

    <template v-else-if="mode === 'stats'">
      <StatsView />
      <p class="help">Échap pour revenir.</p>
    </template>

    <template v-else-if="mode === 'field'">
      <textarea v-if="field === 'notes'" ref="input" v-model="text" rows="5" aria-label="Notes sur le disque" placeholder="Pressage, souvenir, défauts…" />
      <div v-else class="prompt">
        <span class="caret">›</span>
        <input
          ref="input"
          v-model="text"
          :type="field === 'purchase_date' ? 'date' : field === 'year' ? 'number' : 'text'"
          :aria-label="FIELDS[field]"
          :placeholder="FIELDS[field]"
          spellcheck="false"
        />
      </div>
      <p class="help">{{ field === "notes" ? "Ctrl+⏎" : "⏎" }} pour enregistrer · Échap pour annuler<span v-if="field !== 'artist' && field !== 'title' && field !== 'year'"> · vide = effacer</span></p>
    </template>

    <template v-else>
      <template v-if="settings?.shortcut_managed_by_desktop">
        <div class="field"><span>Actuel</span><span>{{ settings.shortcut ?? "non lié" }}</span></div>
        <p class="help">Sous Wayland, le bureau gère les raccourcis globaux : Paramètres → Clavier → Raccourcis clavier → Applications → Crate.</p>
        <button class="link" @click="setMode('commands')">← Retour</button>
      </template>
      <template v-else>
        <div class="field"><span>Actuel</span><span>{{ settings?.shortcut ?? "aucun" }}</span></div>
        <div ref="shortcutBox" class="capture" tabindex="0" aria-label="Appuie sur la nouvelle combinaison de touches" @keydown="onShortcutKey">
          {{ captured || "Appuie sur la nouvelle combinaison…" }}
        </div>
        <p class="help">⏎ pour valider · Échap pour revenir</p>
      </template>
    </template>

    <p v-if="busy" class="help busy">{{ busy }}</p>
    <p v-if="importProgress" class="help">{{ importProgress }}</p>
    <p v-if="error" class="help error" role="alert">{{ error }}</p>
  </section>
</template>

<style scoped>
.palette:focus {
  outline: none;
}
.palette {
  display: flex;
  flex-direction: column;
  max-height: 76vh;
}
.prompt {
  display: flex;
  align-items: center;
  gap: 10px;
}
.caret {
  font-family: var(--font-sans);
  font-size: 22px;
  color: var(--accent);
}
input,
textarea {
  width: 100%;
  background: transparent;
  border: none;
  outline: none;
  font-family: var(--font-sans);
  font-size: 18px;
  color: var(--text);
  padding: 4px 0;
}
input::placeholder,
textarea::placeholder {
  color: var(--ghost);
}
textarea {
  resize: none;
  font-size: 14px;
  border: 1px solid var(--line);
  border-radius: 4px;
  padding: 8px;
  background: rgb(0 0 0 / 0.3);
}
.thin {
  height: 8px;
  margin: 10px 0 6px;
  color: #27272a;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  min-height: 0;
}
li {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 8px;
  border-radius: 3px;
  cursor: pointer;
  color: var(--text-2);
}
.sq {
  color: var(--ghost);
  font-size: 9px;
}
.thumb.avatar {
  border-radius: 999px;
}
.thumb.initials {
  display: grid;
  place-items: center;
  font-size: 12px;
  font-weight: 600;
  color: var(--muted);
}
.thumb {
  width: 36px;
  height: 36px;
  flex: none;
  object-fit: cover;
  border-radius: 3px;
  background: var(--faint);
  opacity: 0.9;
}
.lbl {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.hint {
  color: var(--faint);
  text-transform: uppercase;
  white-space: nowrap;
}
li.active {
  background: rgb(255 255 255 / 0.04);
  box-shadow: inset 2px 0 0 var(--accent);
  color: var(--text);
}
li.active .sq {
  color: var(--accent);
}
li.danger .lbl {
  color: var(--accent);
}
li.group {
  padding: 10px 8px 3px;
  font-size: 10px;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--faint);
  cursor: default;
}
li.group:first-child {
  padding-top: 2px;
}
.wall {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 12px;
  padding: 4px 2px;
}
.wall li {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  gap: 2px;
  padding: 6px;
}
.wall img,
.wall .blank {
  width: 100%;
  aspect-ratio: 1;
  object-fit: cover;
  border-radius: 3px;
  background: var(--faint);
  margin-bottom: 4px;
}
.wall li.active {
  box-shadow: inset 0 0 0 1px var(--accent);
}
.wall .cap {
  font-size: 12px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.wall .sub {
  color: var(--faint);
  font-size: 11px;
}
.empty {
  color: var(--faint);
  cursor: default;
}
.help {
  margin: 8px 0 0;
  color: var(--muted);
  line-height: 1.5;
}
.busy::before {
  content: "◌ ";
  color: var(--accent);
}
.capture {
  margin: 10px 0;
  padding: 18px;
  border: 1px dashed var(--accent);
  border-radius: 4px;
  text-align: center;
  font-family: var(--font-sans);
  font-size: 16px;
  color: var(--text);
  outline: none;
}
.capture:focus {
  background: var(--accent-soft);
}
.link {
  margin-top: 10px;
  align-self: flex-start;
  background: none;
  border: none;
  padding: 0;
  color: var(--accent);
  cursor: pointer;
  text-transform: uppercase;
}
</style>
