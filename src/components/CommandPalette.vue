<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type DiscogsSearchResult, type Settings, type SpotifyAlbum } from "../lib/api";
import { useCollection } from "../composables/useCollection";
import { useSelection } from "../composables/useSelection";
import { THEMES, theme } from "../composables/useTheme";
import { control, hideOverlay, stopPolling, nowPlaying, refreshNowPlaying, refreshStatus, startPolling, status as spotify } from "../composables/useSpotify";

interface Item {
  id: string;
  label: string;
  hint?: string;
  vinylId?: number;
  danger?: boolean;
  run: () => void;
}

type Mode = "commands" | "discogs" | "condition" | "confirm" | "spotifyAlbums" | "token" | "spotifyId" | "notes" | "shortcut";

const CONDITIONS = ["Mint (M)", "Near Mint (NM)", "Very Good Plus (VG+)", "Very Good (VG)", "Good Plus (G+)", "Good (G)", "Fair (F)", "Poor (P)"];
const LIST_MODES: Mode[] = ["commands", "discogs", "condition", "confirm", "spotifyAlbums"];

const { state, load, add, update, remove } = useCollection();
const { currentId, focusedId, current } = useSelection();

const query = ref("");
const active = ref(0);
const mode = ref<Mode>("commands");
const settings = ref<Settings | null>(null);
const discogsResults = ref<DiscogsSearchResult[]>([]);
const spotifyAlbums = ref<SpotifyAlbum[]>([]);
const busy = ref<string | null>(null);
const error = ref<string | null>(null);
const text = ref("");
const captured = ref("");
const input = ref<HTMLInputElement | HTMLTextAreaElement | null>(null);
const shortcutBox = ref<HTMLElement | null>(null);

function setMode(m: Mode) {
  mode.value = m;
  query.value = "";
  captured.value = "";
  error.value = null;
  active.value = 0;
  text.value = m === "notes" ? (current.value?.notes ?? "") : "";
  nextTick(() => (m === "shortcut" ? shortcutBox.value : input.value)?.focus());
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

function searchDiscogs(q: string) {
  setMode("discogs");
  discogsResults.value = [];
  attempt(`Recherche « ${q} » sur Discogs…`, async () => {
    discogsResults.value = await api.discogsSearch(q);
  });
}

function addFromDiscogs(r: DiscogsSearchResult) {
  attempt(`Ajout de ${r.title}…`, async () => {
    const v = await add({ discogs_id: r.id });
    currentId.value = v.id;
    setMode("commands");
  });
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

function connectSpotify() {
  attempt("Autorise Crate dans le navigateur qui vient de s'ouvrir…", async () => {
    await api.spotifyConnect();
    await refreshStatus();
    startPolling();
  });
}

const items = computed<Item[]>(() => {
  const v = current.value;
  switch (mode.value) {
    case "discogs":
      return discogsResults.value.map((r) => ({
        id: `discogs-${r.id}`,
        label: r.title,
        hint: [r.year, r.format].filter(Boolean).join(" · "),
        run: () => addFromDiscogs(r),
      }));
    case "condition":
      return CONDITIONS.map((c) => ({
        id: `cond-${c}`,
        label: c,
        hint: v?.condition === c ? "actuel" : undefined,
        run: () => edit("Enregistrement…", { condition: c }),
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
      : [];
  const transport: Item[] = np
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
  const spotifySettings: Item[] = [
    {
      id: "sp-id",
      label: "Réglages : Spotify Client ID",
      hint: sp?.client_id_set ? "configuré" : "à configurer",
      run: () => setMode("spotifyId"),
    },
    sp?.connected
      ? { id: "sp-off", label: "Spotify : déconnecter", run: () => attempt("…", async () => { await api.spotifyDisconnect(); await refreshStatus(); nowPlaying.value = null; }) }
      : { id: "sp-on", label: "Spotify : connecter", hint: sp?.client_id_set ? undefined : "Client ID requis", run: connectSpotify },
  ];
  const contextual: Item[] = v
    ? [
        { id: "condition", label: `État du disque`, hint: v.condition ?? "non renseigné", run: () => setMode("condition") },
        { id: "notes", label: "Modifier les notes", run: () => setMode("notes") },
        { id: "delete", label: "Retirer de la collection", danger: true, run: () => setMode("confirm") },
      ]
    : [];
  return [
    ...listening,
    ...contextual,
    ...transport,
    ...state.vinyls.map((x) => ({
      id: `vinyl-${x.id}`,
      label: `${x.artist} — ${x.title}`,
      hint: x.year ? String(x.year) : undefined,
      vinylId: x.id,
      run: () => {
        currentId.value = x.id;
        query.value = "";
      },
    })),
    {
      id: "token",
      label: "Réglages : token Discogs",
      hint: s?.discogs_token_set ? "configuré" : "à configurer",
      run: () => setMode("token"),
    },
    {
      id: "theme",
      label: `Thème : passer en ${THEMES[theme.value === "jazz" ? "telemetry" : "jazz"]}`,
      hint: THEMES[theme.value],
      run: () => (theme.value = theme.value === "jazz" ? "telemetry" : "jazz"),
    },
    ...spotifySettings,
    { id: "shortcut", label: "Réglages : raccourci clavier", hint: s?.shortcut ?? undefined, run: () => setMode("shortcut") },
  ];
});

const filtered = computed(() => {
  const words = query.value.toLowerCase().split(/\s+/).filter(Boolean);
  const list = items.value.filter((c) => words.every((w) => c.label.toLowerCase().includes(w))).slice(0, 60);
  const q = query.value.trim();
  if (mode.value === "commands" && q) {
    list.push({ id: "discogs-search", label: `Chercher « ${q} » sur Discogs`, hint: "⏎", run: () => searchDiscogs(q) });
  }
  return list;
});

watch([query, mode], () => (active.value = 0));
// Le bac et l'inspecteur suivent le disque sous le curseur.
watch(
  () => filtered.value[active.value]?.vinylId,
  (id) => (focusedId.value = id ?? null),
);

const placeholder = computed(() => {
  if (mode.value === "discogs") return "Filtrer les résultats Discogs…";
  if (mode.value === "condition") return "État du disque…";
  if (mode.value === "confirm") return "Confirmer ?";
  if (mode.value === "spotifyAlbums") return "Filtrer les albums Spotify…";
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
      spotifyId: "Réglages / Spotify",
      token: "Réglages / Discogs",
      notes: "Notes",
      shortcut: "Réglages / Raccourci",
    })[mode.value],
);

function back() {
  if (mode.value !== "commands") setMode("commands");
  else if (query.value) query.value = "";
  else if (currentId.value !== null) currentId.value = null;
  else hideOverlay();
}

function onKey(e: KeyboardEvent) {
  if (mode.value === "shortcut") return;
  if (e.key === "Escape") {
    e.preventDefault();
    back();
  } else if (mode.value === "token") {
    if (e.key === "Enter") saveToken();
  } else if (mode.value === "spotifyId") {
    if (e.key === "Enter") saveSpotifyId();
  } else if (mode.value === "notes") {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) edit("Enregistrement…", { notes: text.value.trim() });
  } else if (e.key === "ArrowDown") {
    e.preventDefault();
    active.value = Math.min(active.value + 1, filtered.value.length - 1);
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    active.value = Math.max(active.value - 1, 0);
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
  if (!text.value.trim()) return;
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
}

function reset() {
  currentId.value = null;
  setMode("commands");
  load();
  refreshSettings();
  refreshStatus().then(startPolling);
}

onMounted(() => {
  reset();
  listen("palette-shown", reset);
  listen("overlay-hidden", stopPolling);
  // L'overlay se cache dès qu'une autre fenêtre prend le focus.
  getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (!focused) hideOverlay();
  });
});
</script>

<template>
  <section class="panel palette" role="dialog" aria-label="Palette de commandes Crate" @keydown="onKey">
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
      <ul id="palette-list" role="listbox">
        <li
          v-for="(c, i) in filtered"
          :id="`cmd-${c.id}`"
          :key="c.id"
          role="option"
          :aria-selected="i === active"
          :class="{ active: i === active, danger: c.danger }"
          @mousemove="active = i"
          @click="c.run()"
        >
          <span class="sq">■</span>
          <span class="lbl">{{ c.label }}</span>
          <span v-if="c.hint" class="hint">{{ c.hint }}</span>
        </li>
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
        <input ref="input" v-model="text" autocomplete="off" spellcheck="false" placeholder="Colle le Client ID de ton app Spotify puis ⏎" aria-label="Client ID Spotify" :disabled="!!busy" />
      </div>
      <p class="help">
        Crée une app sur developer.spotify.com/dashboard (API : Web API), ajoute la Redirect URI
        <strong>{{ spotify?.redirect_uri ?? "http://127.0.0.1/callback" }}</strong>, puis copie son Client ID.
      </p>
    </template>

    <template v-else-if="mode === 'notes'">
      <textarea ref="input" v-model="text" rows="5" aria-label="Notes sur le disque" placeholder="Pressage, souvenir, défauts…" />
      <p class="help">Ctrl+⏎ pour enregistrer · Échap pour annuler</p>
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
    <p v-if="error" class="help error" role="alert">{{ error }}</p>
  </section>
</template>

<style scoped>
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
