<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import CommandPalette from "./CommandPalette.vue";
import CrateStack from "./CrateStack.vue";
import Inspector from "./Inspector.vue";
import NowPlaying from "./NowPlaying.vue";
import { hideOverlay } from "../composables/useSpotify";
import { useCollection } from "../composables/useCollection";
import { theme } from "../composables/useTheme";
import { useSelection } from "../composables/useSelection";
import { coverSrc } from "../lib/cover";
import { listen } from "@tauri-apps/api/event";

const { state, active } = useCollection();
const count = computed(() => (active.value ? state.vinyls.length : state.all.length));
const activeKind = computed(() => (!active.value ? "" : active.value.is_favorites ? "Favoris" : active.value.kind === "physical" ? "Bac" : "Liste"));
const { shown } = useSelection();
// La pochette sélectionnée, très floutée, teinte l'ambiance de l'overlay.
const tint = computed(() => coverSrc(shown.value?.cover_path ?? null));
const now = ref(new Date());
let timer: number | undefined;
// Rejoue le fondu à chaque ouverture (la fenêtre est cachée, pas démontée).
const root = ref<HTMLElement>();
let unlisten: (() => void) | undefined;
let unlistenHidden: (() => void) | undefined;
let unlistenClosing: (() => void) | undefined;
onMounted(async () => {
  timer = window.setInterval(() => (now.value = new Date()), 1000);
  // Caché dès la fermeture : à la réouverture, rien ne s'affiche avant que la taille soit stable.
  // Fermeture : animation inverse (200 ms, CLOSE_MS côté Rust) avant que la fenêtre soit cachée.
  unlistenClosing = await listen("overlay-closing", () => {
    root.value?.classList.remove("opening");
    root.value?.classList.add("closing");
  });
  unlistenHidden = await listen("overlay-hidden", () => {
    if (!root.value) return;
    root.value.style.visibility = "hidden";
    root.value.classList.remove("closing");
  });
  unlisten = await listen("palette-shown", async () => {
    const el = root.value;
    if (!el) return;
    // La fenêtre peut être redimensionnée juste après son affichage (Wayland) : on reste
    // invisible jusqu'à ce que sa taille ne bouge plus, sinon le contenu saute.
    el.style.visibility = "hidden";
    await new Promise<void>((done) => {
      // GNOME zoome la fenêtre à l'ouverture (~250 ms) : vide, ce zoom ne se voit pas ;
      // le voile n'apparaît qu'ensuite, en fondu, à sa taille finale.
      const start = Date.now();
      let settle = window.setTimeout(finish, 300);
      const cap = window.setTimeout(finish, 800);
      const onResize = () => {
        window.clearTimeout(settle);
        settle = window.setTimeout(finish, Math.max(120, 300 - (Date.now() - start)));
      };
      function finish() {
        window.clearTimeout(settle);
        window.clearTimeout(cap);
        window.removeEventListener("resize", onResize);
        done();
      }
      window.addEventListener("resize", onResize);
    });
    // Retirer puis remettre la classe relance les animations (même déjà terminées).
    el.classList.remove("opening");
    void el.offsetWidth;
    el.classList.add("opening");
    el.style.visibility = "";
    // Un élément invisible ne prend pas le focus : la palette l'a demandé trop tôt.
    el.querySelector<HTMLElement>(".palette input, .palette textarea")?.focus();
  });
});
onUnmounted(() => {
  window.clearInterval(timer);
  unlisten?.();
  unlistenHidden?.();
  unlistenClosing?.();
});
</script>

<template>
  <div ref="root" class="overlay dot-grid" style="visibility: hidden" @mousedown.self="hideOverlay()">
    <Transition name="tint">
      <div v-if="tint" :key="tint" class="tint layer" :style="{ backgroundImage: `url(&quot;${tint}&quot;)` }" />
    </Transition>
    <div class="scanlines layer" />
    <div class="vignette layer" />

    <aside class="col left">
      <section class="panel">
        <div class="row">
          <div v-if="theme !== 'telemetry'" class="label stack">
            <div class="big brand">Crate</div>
            <div v-if="active">{{ activeKind }} « {{ active.name }} »</div>
            <div v-else>ma collection de vinyles</div>
          </div>
          <div v-else class="label stack">
            <div>Crate / Collection</div>
            <div>de vinyles</div>
            <div>{{ active ? `${activeKind} / ${active.name}` : "Bac personnel — live" }}</div>
          </div>
          <div class="right">
            <div class="big count">{{ theme !== "telemetry" ? `${count} disque${count > 1 ? "s" : ""}` : `LP / ${String(count).padStart(3, "0")}` }}</div>
            <span class="badge">{{ active ? "Collection ouverte" : "En rotation" }}</span>
          </div>
        </div>
        <div class="hatch" />
        <div class="row end">
          <div class="label stack">
            <div>{{ theme !== "telemetry" ? "Discogs · Spotify" : "Src. / Discogs" }}</div>
            <div v-if="theme === 'telemetry'">Lect. / Spotify</div>
          </div>
          <div class="big clock">{{ now.toLocaleTimeString("fr-FR", theme !== "telemetry" ? { hour: "2-digit", minute: "2-digit" } : {}) }}</div>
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

}
.layer {
  position: absolute;
  inset: 0;
  pointer-events: none;

}
.tint {
  background-size: cover;
  background-position: center;
  filter: blur(90px) saturate(1.5);
  transform: scale(1.3);
  opacity: 0.22;
}
.tint-enter-active,
.tint-leave-active {
  transition: opacity 0.9s ease;
}
.tint-enter-from,
.tint-leave-to {
  opacity: 0 !important;
}
@media (prefers-reduced-motion: reduce) {
  .tint-enter-active,
  .tint-leave-active {
    transition-duration: 0.01s;
  }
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
/* Le voile : fondu seul, à pleine taille. Les panneaux : léger zoom. */
@keyframes veil {
  from {
    background-color: transparent;
  }
}
.overlay.closing {
  animation: veil 0.18s ease-in reverse forwards;
}
.closing .layer {
  animation: fade 0.18s ease-in reverse forwards;
}
.closing .col {
  animation: rise 0.16s ease-in reverse forwards;
}
.overlay.opening {
  animation: veil 0.25s ease-out;
}
.opening .layer {
  animation: fade 0.25s ease-out;
}
.opening .col {
  animation: rise 0.22s cubic-bezier(0.2, 0.8, 0.2, 1) both;
}
@keyframes rise {
  from {
    opacity: 0;
    transform: scale(0.96);
  }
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
