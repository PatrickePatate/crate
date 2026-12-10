<script setup lang="ts">
import { computed } from "vue";
import { coverSrc } from "../lib/cover";
import { useCollection } from "../composables/useCollection";
import { useSelection } from "../composables/useSelection";

const { state, active } = useCollection();
const { shown, currentId } = useSelection();

const VISIBLE = 6;
const index = computed(() => Math.max(0, state.vinyls.findIndex((v) => v.id === shown.value?.id)));
// Disques autour de la sélection : ceux d'avant sont basculés vers l'arrière, comme dans un bac.
const records = computed(() =>
  state.vinyls
    .map((v, i) => ({ v, offset: i - index.value }))
    .filter((r) => Math.abs(r.offset) <= VISIBLE),
);
</script>

<template>
  <section class="panel">
    <header class="panel-head">
      <span class="panel-title">{{ active ? active.name : "Toute la collection" }}</span>
      <span class="meta">
        <template v-if="state.filters.decade || state.filters.genre">{{ [state.filters.decade && `${state.filters.decade}s`, state.filters.genre].filter(Boolean).join(" · ") }} — </template>
        {{ state.vinyls.length ? `${index + 1} / ${state.vinyls.length}` : "Vide" }}
      </span>
    </header>
    <div v-if="!state.vinyls.length" class="empty">
      <template v-if="active">Rien dans « {{ active.name }} » pour l'instant. Ouvre un disque puis « Ranger dans une collection », ou reviens à « Toute la collection » dans la palette.</template>
      <template v-else>Bac vide. Tape un artiste ou un album dans la palette pour chercher sur Discogs.</template>
    </div>
    <div v-else class="crate" aria-hidden="true">
      <div
        v-for="{ v, offset } in records"
        :key="v.id"
        class="sleeve"
        :class="{ on: offset === 0 }"
        :style="{
          transform: offset > 0
            ? `translateY(${-offset * 16}px) translateZ(${-offset * 40}px)`
            : `translateY(${-offset * 22}px) rotateX(${offset < 0 ? 72 : 0}deg)`,
          zIndex: 100 - Math.abs(offset),
          opacity: offset < 0 ? 0.5 : 1 - offset * 0.1,
          filter: offset > 0 ? `brightness(${1 - offset * 0.12})` : undefined,
        }"
        @click="currentId = v.id"
      >
        <img v-if="v.cover_path" :src="coverSrc(v.cover_path) ?? undefined" alt="" />
        <span v-else class="noart">{{ v.artist }}<br />{{ v.title }}</span>
      </div>
    </div>
  </section>
</template>

<style scoped>
.empty {
  color: var(--muted);
  line-height: 1.5;
}
.crate {
  position: relative;
  height: 300px;
  perspective: 900px;
  perspective-origin: 50% 20%;
  border-radius: 4px;
  background: rgb(0 0 0 / 0.4);
  border: 1px solid rgb(255 255 255 / 0.05);
  overflow: hidden;
}
.sleeve {
  position: absolute;
  left: 50%;
  top: 80px;
  width: 190px;
  height: 190px;
  margin-left: -95px;
  transform-origin: 50% 100%;
  transition: transform 0.35s cubic-bezier(0.2, 0.8, 0.2, 1), opacity 0.35s;
  border-radius: 2px;
  background: #18181b;
  box-shadow: 0 8px 24px rgb(0 0 0 / 0.7);
  cursor: pointer;
  overflow: hidden;
}
.sleeve.on {
  box-shadow: 0 0 0 1px var(--accent), 0 0 32px rgb(255 59 59 / 0.35);
}
.sleeve img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}
.noart {
  display: grid;
  place-items: center;
  height: 100%;
  padding: 12px;
  text-align: center;
  color: var(--muted);
  text-transform: uppercase;
}
</style>
