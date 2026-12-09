import { computed, reactive } from "vue";
import { api, type NewVinyl, type SortKey, type Vinyl, type VinylUpdate, type VinylFilters } from "../lib/api";

const state = reactive({
  vinyls: [] as Vinyl[],
  /** Collection complète, sans filtre : facettes (décennies, genres) et statistiques. */
  all: [] as Vinyl[],
  filters: { sort: "added_at" } as VinylFilters,
  loading: false,
  error: null as string | null,
});

export function useCollection() {
  const count = computed(() => state.vinyls.length);

  async function load() {
    state.loading = true;
    state.error = null;
    try {
      const filtered = state.filters.decade != null || state.filters.genre != null;
      [state.vinyls, state.all] = await Promise.all([
        api.listVinyls(state.filters),
        filtered ? api.listVinyls({ sort: state.filters.sort }) : Promise.resolve(null),
      ]).then(([v, all]) => [v, all ?? v]);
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

  async function setFilter(patch: Pick<VinylFilters, "decade" | "genre">) {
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

  return { state, count, load, setSearch, setSort, setFilter, add, update, remove };
}
