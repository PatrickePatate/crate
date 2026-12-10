<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, type ChatMessage, type Recommendation } from "../lib/api";
import { discogsUrl, spotifySearchUrl } from "../lib/sources";

const props = defineProps<{ handle: string; name: string }>();

const messages = ref<ChatMessage[]>([]);
const draft = ref("");
const error = ref<string | null>(null);
const list = ref<HTMLElement | null>(null);
const field = ref<HTMLInputElement | null>(null);
let timer: number | undefined;

async function poll() {
  try {
    const after = messages.value[messages.value.length - 1]?.id ?? null;
    const fresh = await api.getMessages(props.handle, after);
    if (fresh.length) {
      messages.value.push(...fresh.filter((m) => !messages.value.some((x) => x.id === m.id)));
      await nextTick();
      list.value?.scrollTo({ top: list.value.scrollHeight });
    }
  } catch (e) {
    error.value = String(e);
  }
}

async function send() {
  const body = draft.value.trim();
  if (!body) return;
  error.value = null;
  try {
    messages.value.push(await api.sendMessage(props.handle, body));
    draft.value = "";
    await nextTick();
    list.value?.scrollTo({ top: list.value.scrollHeight });
  } catch (e) {
    // 403 : le pote est en « ne pas déranger » ; le serveur donne le message.
    error.value = String(e);
  }
}

/** Heure du message, précédée du jour s'il n'est pas d'aujourd'hui. */
function stamp(iso: string) {
  const d = new Date(iso);
  const time = d.toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });
  return d.toDateString() === new Date().toDateString() ? time : `${d.toLocaleDateString("fr-FR", { day: "numeric", month: "short" })} · ${time}`;
}

const listenUrl = (r: Recommendation) => r.spotify_url ?? spotifySearchUrl(r.artist, r.title);

onMounted(() => {
  poll();
  timer = window.setInterval(poll, 5000);
  field.value?.focus();
});
onUnmounted(() => window.clearInterval(timer));
</script>

<template>
  <div class="chat">
    <header class="head">
      <span class="dot" aria-hidden="true" />
      <span>Discussion avec <b>{{ name }}</b></span>
    </header>
    <ul ref="list" class="thread" aria-live="polite">
      <li v-for="m in messages" :key="m.id" :class="{ mine: m.from_me }">
        <div v-if="m.recommendation" class="reco">
          <img v-if="m.recommendation.cover_url" :src="m.recommendation.cover_url" alt="" referrerpolicy="no-referrer" />
          <div class="reco-text">
            <span class="kicker">{{ m.from_me ? "Tu as recommandé" : "À écouter" }}</span>
            <span class="title">{{ m.recommendation.title }}</span>
            <span class="sub">{{ m.recommendation.artist }}</span>
            <div class="actions">
              <button class="link" @click="openUrl(listenUrl(m.recommendation))">Spotify</button>
              <button v-if="m.recommendation.discogs_id" class="link" @click="openUrl(discogsUrl(m.recommendation.discogs_id))">Discogs</button>
            </div>
          </div>
        </div>
        <q v-if="m.recommendation?.note">{{ m.recommendation.note }}</q>
        <span v-if="m.body" class="body">{{ m.body }}</span>
        <time :datetime="m.created_at">{{ stamp(m.created_at) }}</time>
      </li>
      <li v-if="!messages.length" class="empty">Aucun message. Dis bonjour à {{ name }}.</li>
    </ul>
    <div class="compose">
      <span class="caret">›</span>
      <input ref="field" v-model="draft" :placeholder="`Écrire à ${name}…`" :aria-label="`Message à ${name}`" spellcheck="false" @keydown.enter.prevent="send" />
      <span class="kbd" aria-hidden="true">⏎</span>
    </div>
    <p v-if="error" class="err" role="alert">{{ error }}</p>
  </div>
</template>

<style scoped>
.head {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  border-bottom: 1px solid var(--line);
  color: var(--muted);
  font-size: 12px;
}
.head b {
  color: var(--text, inherit);
  font-weight: 600;
}
.dot {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background: var(--accent);
}
.thread {
  list-style: none;
  margin: 0;
  padding: 12px;
  height: 46vh;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.thread li {
  align-self: flex-start;
  max-width: 78%;
  display: grid;
  gap: 4px;
  padding: 7px 11px 5px;
  border-radius: 14px 14px 14px 4px;
  background: color-mix(in srgb, var(--line) 55%, transparent);
  overflow-wrap: anywhere;
}
.thread li.mine {
  align-self: flex-end;
  border-radius: 14px 14px 4px 14px;
  background: color-mix(in srgb, var(--accent) 22%, transparent);
}
.thread li.empty {
  align-self: center;
  margin: auto;
  background: none;
  color: var(--muted);
}
.body {
  line-height: 1.4;
}
time {
  justify-self: end;
  color: var(--muted);
  font-size: 10px;
  font-variant-numeric: tabular-nums;
}
q {
  font-style: italic;
  font-size: 13px;
}
.reco {
  display: flex;
  gap: 10px;
  align-items: center;
}
.reco img {
  width: 56px;
  height: 56px;
  flex: none;
  object-fit: cover;
  border-radius: 3px;
  box-shadow: 0 2px 8px rgb(0 0 0 / 0.35);
}
.reco-text {
  display: grid;
  gap: 1px;
  min-width: 0;
}
.kicker {
  color: var(--accent);
  font-size: 10px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
}
.title {
  font-weight: 600;
}
.sub {
  color: var(--muted);
  font-size: 13px;
}
.link {
  background: none;
  border: none;
  padding: 0;
  color: var(--accent);
  cursor: pointer;
  font-size: 11px;
  text-transform: uppercase;
  letter-spacing: 0.06em;
}
.actions {
  display: flex;
  gap: 12px;
  margin-top: 3px;
}
.compose {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 12px;
  border-top: 1px solid var(--line);
}
.compose input {
  flex: 1;
  background: none;
  border: 0;
  outline: 0;
  color: inherit;
  font: inherit;
}
.kbd {
  color: var(--muted);
  font-size: 12px;
}
.err {
  margin: 0;
  padding: 0 12px 8px;
  color: var(--danger, #e5484d);
}
</style>
