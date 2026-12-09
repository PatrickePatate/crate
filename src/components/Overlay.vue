<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import CommandPalette from "./CommandPalette.vue";
import CrateStack from "./CrateStack.vue";
import Inspector from "./Inspector.vue";
import NowPlaying from "./NowPlaying.vue";
import { hideOverlay } from "../composables/useSpotify";
import { useCollection } from "../composables/useCollection";
import { theme } from "../composables/useTheme";

const { count } = useCollection();
const now = ref(new Date());
let timer: number | undefined;
onMounted(() => (timer = window.setInterval(() => (now.value = new Date()), 1000)));
onUnmounted(() => window.clearInterval(timer));
</script>

<template>
  <div class="overlay dot-grid" @mousedown.self="hideOverlay()">
    <div class="scanlines layer" />
    <div class="vignette layer" />

    <aside class="col left">
      <section class="panel">
        <div class="row">
          <div v-if="theme === 'jazz'" class="label stack">
            <div class="big brand">Crate</div>
            <div>ma collection de vinyles</div>
          </div>
          <div v-else class="label stack">
            <div>Crate / Collection</div>
            <div>de vinyles</div>
            <div>Bac personnel — live</div>
          </div>
          <div class="right">
            <div class="big count">{{ theme === "jazz" ? `${count} disque${count > 1 ? "s" : ""}` : `LP / ${String(count).padStart(3, "0")}` }}</div>
            <span class="badge">En rotation</span>
          </div>
        </div>
        <div class="hatch" />
        <div class="row end">
          <div class="label stack">
            <div>{{ theme === "jazz" ? "Discogs · Spotify" : "Src. / Discogs" }}</div>
            <div v-if="theme !== 'jazz'">Lect. / Spotify</div>
          </div>
          <div class="big clock">{{ now.toLocaleTimeString("fr-FR", theme === "jazz" ? { hour: "2-digit", minute: "2-digit" } : {}) }}</div>
        </div>
      </section>
      <CrateStack />
      <NowPlaying />
    </aside>

    <main class="col center">
      <CommandPalette />
    </main>

    <aside class="col right-col">
      <Inspector />
    </aside>

    <footer class="footer label">
      <span>↑↓ naviguer · ⏎ valider · Échap revenir / fermer</span>
      <span>© Discogs · Crate</span>
    </footer>
  </div>
</template>

<style scoped>
.overlay {
  position: fixed;
  inset: 0;
  background-color: rgb(7 8 10 / 0.82);
  display: grid;
  grid-template-columns: 340px minmax(0, 620px) 320px;
  justify-content: center;
  align-items: start;
  gap: 20px;
  padding: 8vh 20px 40px;
  animation: fade 0.15s ease-out;
}
.layer {
  position: absolute;
  inset: 0;
  pointer-events: none;
}
.vignette {
  background: radial-gradient(ellipse at center, transparent 55%, rgb(0 0 0 / 0.75));
}
.col {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-height: 0;
}
.row {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
}
.row.end {
  align-items: flex-end;
}
.stack {
  line-height: 1.35;
  letter-spacing: 0.03em;
}
.right {
  text-align: right;
}
.brand {
  font-size: 28px;
  font-style: italic;
  color: var(--text);
  margin-bottom: 2px;
}
.count {
  font-size: 30px;
}
.clock {
  font-size: 24px;
  font-variant-numeric: tabular-nums;
  color: var(--text-2);
}
.footer {
  position: absolute;
  left: 20px;
  right: 20px;
  bottom: 14px;
  display: flex;
  justify-content: space-between;
  font-size: 10px;
  letter-spacing: 0.15em;
  pointer-events: none;
}
@keyframes fade {
  from {
    opacity: 0;
  }
}
@media (max-width: 1100px) {
  .overlay {
    grid-template-columns: minmax(0, 620px);
  }
  .left,
  .right-col {
    display: none;
  }
}
</style>
