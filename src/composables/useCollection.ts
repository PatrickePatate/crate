import { computed, reactive } from "vue";
import { api, type CollectionInfo, type NewVinyl, type SortKey, type Vinyl, type VinylUpdate, type VinylFilters } from "../lib/api";

const state = reactive({
  vinyls: [] as Vinyl[],
  /** Collection complète, sans filtre : facettes (décennies, genres) et statistiques. */
  all: [] as Vinyl[],
  /** Collections du serveur (vide en mode local). */
  collections: [] as CollectionInfo[],
  filters: { sort: "added_at" } as VinylFilters,
  loading: false,
  error: null as string | null,
});

export function useCollection() {
  const count = computed(() => state.vinyls.length);
  /** Collection ouverte, ou null pour toute la collection. */
  const active = computed(() => state.collections.find((c) => c.id === state.filters.collection) ?? null);

  async function load() {
    state.loading = true;
    state.error = null;
    try {
      const { collection, ...filters } = state.filters;
      const filtered = filters.decade != null || filters.genre != null || collection != null;
      const [vinyls, all, collections] = await Promise.all([
        api.listVinyls(filters),
        filtered ? api.listVinyls({ sort: filters.sort }) : Promise.resolve(null),
        api.listCollections(),
      ]);
      state.vinyls = collection != null ? vinyls.filter((v) => v.collection_ids?.includes(collection)) : vinyls;
      state.all = all ?? vinyls;
      state.collections = collections;
    } catch (e) {
      state.error = String(e);
    } finally {
      state.loading = false;
    }
  }

  async function setSearch(search: string) {
    state.filters.search = search.trim() ? search.trim() : undefined;
    await load();
  }

  async function setSort(sort: SortKey) {
    state.filters.sort = sort;
    await load();
  }

  async function setFilter(patch: Pick<VinylFilters, "decade" | "genre" | "collection">) {
    Object.assign(state.filters, patch);
    await load();
  }

  async function add(input: NewVinyl): Promise<Vinyl> {
    const v = await api.addVinyl(input);
    await load();
    return v;
  }

  async function update(id: number, update: VinylUpdate): Promise<Vinyl | null> {
    const v = await api.updateVinyl(id, update);
    await load();
    return v;
  }

  async function remove(id: number): Promise<void> {
    await api.deleteVinyl(id);
    await load();
  }

  /** Remplace les collections d'un disque ; un seul bac physique à la fois. */
  async function setCollections(id: number, ids: number[]): Promise<void> {
    await api.setVinylCollections(id, ids);
    await load();
  }

  async function createCollection(name: string, kind: "physical" | "list"): Promise<CollectionInfo | undefined> {
    state.collections = await api.createCollection(name, kind);
    return state.collections.find((c) => c.name === name.trim());
  }

  return { state, count, active, load, setSearch, setSort, setFilter, add, update, remove, setCollections, createCollection };
}
