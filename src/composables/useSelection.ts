import { computed, ref } from "vue";
import { useCollection } from "./useCollection";
import type { Vinyl } from "../lib/api";

/** Disque ouvert (choisi avec Entrée) et disque survolé dans la palette. */
export const currentId = ref<number | null>(null);
export const focusedId = ref<number | null>(null);
/** Pressage Discogs consulté sans être ajouté : affiché dans l'inspecteur, jamais enregistré. */
export const preview = ref<Vinyl | null>(null);

export function useSelection() {
  const { state } = useCollection();
  const shownId = computed(() => currentId.value ?? focusedId.value);
  const shown = computed(() => preview.value ?? state.vinyls.find((v) => v.id === shownId.value) ?? null);
  const current = computed(() => state.vinyls.find((v) => v.id === currentId.value) ?? null);
  return { currentId, focusedId, shown, current };
}
