<script setup lang="ts">
import { computed } from "vue";
import { useCollection } from "../composables/useCollection";

const { state } = useCollection();

function top(values: (string | number | null | undefined)[], n = 6) {
  const counts = new Map<string, number>();
  for (const v of values) if (v != null && v !== "") counts.set(String(v), (counts.get(String(v)) ?? 0) + 1);
  return [...counts.entries()].sort((a, b) => b[1] - a[1]).slice(0, n);
}

const all = computed(() => state.all);
const decades = computed(() =>
  top(all.value.map((v) => v.year && `${Math.floor(v.year / 10) * 10}s`), 12).sort((a, b) => a[0].localeCompare(b[0])),
);
const sections = computed(() => [
  { title: "Par décennie", rows: decades.value },
  { title: "Genres", rows: top(all.value.flatMap((v) => v.genres)) },
  { title: "Artistes", rows: top(all.value.map((v) => v.artist), 5) },
  { title: "Labels", rows: top(all.value.map((v) => v.label), 5) },
]);
const linked = computed(() => all.value.filter((v) => v.spotify_album_id).length);
const oldest = computed(() => all.value.filter((v) => v.year).sort((a, b) => a.year! - b.year!)[0]);
</script>

<template>
  <div class="stats">
    <div class="kpis">
      <div><div class="big n">{{ all.length }}</div><div class="label">disques</div></div>
      <div><div class="big n">{{ new Set(all.map((v) => v.artist)).size }}</div><div class="label">artistes</div></div>
      <div><div class="big n">{{ linked }}</div><div class="label">liés à Spotify</div></div>
    </div>
    <p v-if="oldest" class="help">Le plus ancien : {{ oldest.artist }} — {{ oldest.title }} ({{ oldest.year }})</p>
    <div class="hatch thin" />
    <div class="grid">
      <section v-for="s in sections" :key="s.title">
        <div class="label sub">{{ s.title }}</div>
        <div v-for="[name, n] in s.rows" :key="name" class="row">
          <span class="name">{{ name }}</span>
          <span class="bar"><span :style="{ width: `${(n / Math.max(1, ...s.rows.map((r) => r[1]))) * 100}%` }" /></span>
          <span class="n2">{{ n }}</span>
        </div>
        <div v-if="!s.rows.length" class="help">—</div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.kpis {
  display: flex;
  gap: 28px;
}
.n {
  font-size: 28px;
}
.grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px 24px;
  overflow-y: auto;
}
.sub {
  margin-bottom: 6px;
}
.row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 70px 2em;
  gap: 8px;
  align-items: center;
  padding: 1px 0;
}
.name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-2);
}
.bar {
  height: 3px;
  border-radius: 2px;
  background: var(--line);
}
.bar span {
  display: block;
  height: 100%;
  border-radius: 2px;
  background: var(--accent);
}
.n2 {
  text-align: right;
  color: var(--faint);
  font-variant-numeric: tabular-nums;
}
.help {
  margin: 8px 0 0;
  color: var(--muted);
}
.thin {
  height: 8px;
  margin: 12px 0;
}
</style>
