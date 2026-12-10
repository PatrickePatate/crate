<script setup lang="ts">
import { coverSrc } from "../lib/cover";
import { useSelection } from "../composables/useSelection";
import { theme } from "../composables/useTheme";
import { ref, watch } from "vue";
import { playSummary } from "../composables/usePlays";

const { shown, currentId } = useSelection();
const plays = ref<string | null>(null);
watch(
  () => shown.value?.id,
  async (id) => {
    plays.value = null;
    if (id) plays.value = await playSummary(id);
  },
  { immediate: true },
);
</script>

<template>
  <section v-if="shown" class="panel inspector">
    <header class="panel-head">
      <span class="panel-title">{{ theme !== "telemetry" ? "Sur la platine" : `Disque / ${shown.discogs_id}` }}</span>
      <span class="meta">{{ shown.condition ?? "État ?" }}</span>
    </header>
    <!-- Disque ouvert (⏎) : le vinyle sort de sa pochette et tourne. -->
    <div class="cover" :class="{ out: currentId === shown.id }">
      <img v-if="shown.cover_path" :src="coverSrc(shown.cover_path) ?? undefined" alt="" />
      <div class="disc" />
    </div>
    <div class="label">{{ shown.artist }}</div>
    <div class="big title">{{ shown.title }}</div>
    <div class="hatch thin" />
    <div class="field"><span>Label</span><span>{{ shown.label ?? "—" }}</span></div>
    <div class="field"><span>Année</span><span>{{ shown.year ?? "—" }}</span></div>
    <div class="field"><span>Genre</span><span>{{ shown.genres.join(", ") || "—" }}</span></div>
    <div class="field"><span>Acheté</span><span>{{ shown.purchase_date ?? "—" }}</span></div>
    <div class="field"><span>Ajouté</span><span>{{ shown.added_at.slice(0, 10) }}</span></div>
    <div v-if="plays" class="field"><span>Écoutes</span><span>{{ plays }}</span></div>
    <div class="field"><span>Spotify</span><span>{{ shown.spotify_album_id ? "album associé" : "—" }}</span></div>
    <template v-if="shown.tracklist.length">
      <div class="hatch thin" />
      <div class="label sub">Tracklist / {{ String(shown.tracklist.length).padStart(2, "0") }}</div>
      <ol class="tracks">
        <li v-for="t in shown.tracklist" :key="t.position + t.title">
          <span class="pos">{{ t.position }}</span>
          <span class="t">{{ t.title }}</span>
          <span class="dur">{{ t.duration }}</span>
        </li>
      </ol>
    </template>
    <p v-if="shown.notes" class="notes">« {{ shown.notes }} »</p>
  </section>
  <section v-else class="panel">
    <header class="panel-head">
      <span class="panel-title">{{ theme !== "telemetry" ? "La platine" : "Inspecteur" }}</span>
      <span class="meta">Inactif</span>
    </header>
    <p class="idle">Sélectionne un disque dans la palette pour l'inspecter.</p>
    <p class="hint">Tape un nom · ↑↓ · ⏎</p>
  </section>
</template>

<style scoped>
.cover {
  position: relative;
  aspect-ratio: 1.08;
  margin-bottom: 12px;
}
.cover img {
  position: relative;
  z-index: 1;
  width: 76%;
  aspect-ratio: 1;
  object-fit: cover;
  border-radius: 2px;
  box-shadow: 0 10px 30px rgb(0 0 0 / 0.7);
}
.disc {
  position: absolute;
  top: 2%;
  left: 26%;
  width: 72%;
  aspect-ratio: 1;
  border-radius: 50%;
  background: radial-gradient(circle, var(--accent) 0 9%, #111 9.5% 11%, transparent 11.5%),
    repeating-radial-gradient(circle, #0b0b0c 0 2px, #1f1f23 2px 3px);
  box-shadow: 0 0 0 1px rgb(255 255 255 / 0.06), 0 10px 30px rgb(0 0 0 / 0.6);
  transition: left 0.7s cubic-bezier(0.2, 0.8, 0.2, 1);
}
.cover.out .disc {
  left: 30%;
  animation: spin 3.6s linear infinite;
}
.title {
  font-size: 20px;
  margin-top: 2px;
  line-height: 1.15;
}
.thin {
  height: 8px;
  color: #27272a;
}
.sub {
  margin-bottom: 6px;
}
.tracks {
  list-style: none;
  margin: 0;
  padding: 0;
  max-height: 22vh;
  overflow-y: auto;
}
.tracks li {
  display: flex;
  gap: 8px;
  padding: 1px 0;
}
.pos {
  width: 2.5em;
  color: var(--faint);
}
.t {
  flex: 1;
  color: var(--text-2);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.dur {
  color: var(--faint);
  font-variant-numeric: tabular-nums;
}
.notes {
  margin: 10px 0 0;
  color: var(--muted);
  font-style: italic;
}
.idle {
  margin: 0;
  color: var(--muted);
}
.hint {
  margin: 8px 0 0;
  color: var(--ghost);
}
@keyframes spin {
  to {
    transform: rotate(1turn);
  }
}
</style>
