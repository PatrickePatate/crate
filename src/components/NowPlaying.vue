<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { nowPlaying, status } from "../composables/useSpotify";

// Progression interpolée entre deux sondages, pour une barre fluide.
const tick = ref(Date.now());
let fetchedAt = Date.now();
let timer: number | undefined;
onMounted(() => (timer = window.setInterval(() => (tick.value = Date.now()), 500)));
onUnmounted(() => window.clearInterval(timer));

const progress = computed(() => {
  const np = nowPlaying.value;
  if (!np || !np.duration_ms) return 0;
  const elapsed = np.is_playing ? tick.value - fetchedAt : 0;
  return Math.min(1, (np.progress_ms + elapsed) / np.duration_ms);
});

const fmt = (ms: number) => `${Math.floor(ms / 60000)}:${String(Math.floor((ms % 60000) / 1000)).padStart(2, "0")}`;

watch(nowPlaying, () => (fetchedAt = Date.now()));
</script>

<template>
  <section v-if="status?.connected || nowPlaying" class="panel now">
    <header class="panel-head">
      <span class="panel-title">En écoute</span>
      <span class="meta">{{ nowPlaying ? (nowPlaying.is_playing ? nowPlaying.device ?? (nowPlaying.source === "system" ? "Lecteur du système" : "Spotify") : "En pause") : "Silence" }}</span>
    </header>
    <div v-if="nowPlaying" class="row">
      <img v-if="nowPlaying.image" :src="nowPlaying.image" alt="" class="art" :class="{ spinning: nowPlaying.is_playing }" />
      <div class="txt">
        <div class="big track">{{ nowPlaying.track }}</div>
        <div class="label">{{ nowPlaying.artist }} · {{ nowPlaying.album }}</div>
      </div>
    </div>
    <p v-else class="idle">Rien ne tourne. Ouvre un disque et choisis « Écouter sur Spotify ».</p>
    <template v-if="nowPlaying">
      <div class="bar" role="progressbar" :aria-valuenow="Math.round(progress * 100)" aria-valuemin="0" aria-valuemax="100">
        <span :style="{ width: `${progress * 100}%` }" />
      </div>
      <div class="times label">
        <span>{{ fmt(progress * nowPlaying.duration_ms) }}</span>
        <span>{{ fmt(nowPlaying.duration_ms) }}</span>
      </div>
    </template>
  </section>
</template>

<style scoped>
.row {
  display: flex;
  gap: 12px;
  align-items: center;
}
.art {
  width: 52px;
  height: 52px;
  border-radius: 50%;
  object-fit: cover;
  box-shadow: 0 0 0 3px #111, 0 6px 18px rgb(0 0 0 / 0.5);
}
.spinning {
  animation: spin 6s linear infinite;
}
.txt {
  min-width: 0;
}
.track {
  font-size: 16px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.label {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.idle {
  margin: 0;
  color: var(--muted);
}
.bar {
  margin-top: 12px;
  height: 3px;
  border-radius: 2px;
  background: var(--line);
  overflow: hidden;
}
.bar span {
  display: block;
  height: 100%;
  background: var(--accent);
  transition: width 0.5s linear;
}
.times {
  display: flex;
  justify-content: space-between;
  margin-top: 4px;
  font-variant-numeric: tabular-nums;
}
@keyframes spin {
  to {
    transform: rotate(1turn);
  }
}
</style>
