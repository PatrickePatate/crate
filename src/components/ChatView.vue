<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, type ChatMessage, type Recommendation } from "../lib/api";
import { discogsUrl, spotifySearchUrl } from "../lib/sources";
import { ago } from "../composables/usePlays";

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
    <ul ref="list" class="thread" aria-live="polite">
      <li v-for="m in messages" :key="m.id" :class="{ mine: m.from_me }">
        <div v-if="m.recommendation" class="reco">
          <div class="who">{{ m.recommendation.artist }} — {{ m.recommendation.title }}</div>
          <div v-if="m.recommendation.album" class="sub">{{ m.recommendation.album }}</div>
          <div v-if="m.recommendation.note" class="sub">« {{ m.recommendation.note }} »</div>
          <div class="actions">
            <button class="link" @click="openUrl(listenUrl(m.recommendation))">Écouter sur Spotify</button>
            <button v-if="m.recommendation.discogs_id" class="link" @click="openUrl(discogsUrl(m.recommendation.discogs_id))">Ouvrir dans Discogs</button>
          </div>
        </div>
        <span v-if="m.body">{{ m.body }}</span>
        <small>{{ ago(m.created_at) }}</small>
      </li>
      <li v-if="!messages.length" class="empty">Aucun message. Dis bonjour à {{ name }}.</li>
    </ul>
    <div class="compose">
      <span class="caret">›</span>
      <input ref="field" v-model="draft" :placeholder="`Écrire à ${name}…`" :aria-label="`Message à ${name}`" spellcheck="false" @keydown.enter.prevent="send" />
    </div>
    <p v-if="error" class="err" role="alert">{{ error }}</p>
  </div>
</template>

<style scoped>
.thread {
  list-style: none;
  margin: 0;
  padding: 8px 12px;
  max-height: 46vh;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.thread li {
  align-self: flex-start;
  max-width: 80%;
  padding: 6px 10px;
  border: 1px solid var(--line);
}
.thread li.mine {
  align-self: flex-end;
  border-color: var(--accent);
}
.thread li.empty {
  align-self: center;
  border: 0;
  color: var(--muted);
}
small {
  display: block;
  color: var(--muted);
  font-size: 11px;
}
.who {
  font-weight: 600;
}
.sub {
  color: var(--muted);
}
.link {
  background: none;
  border: none;
  padding: 0;
  color: var(--accent);
  cursor: pointer;
  text-transform: uppercase;
}
.actions {
  display: flex;
  gap: 12px;
  margin: 4px 0;
}
.compose {
  display: flex;
  gap: 8px;
  padding: 8px 12px;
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
.err {
  margin: 0;
  padding: 0 12px 8px;
  color: var(--danger, #e5484d);
}
</style>
