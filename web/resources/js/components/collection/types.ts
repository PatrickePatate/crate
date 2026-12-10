export interface Track {
    position: string;
    title: string;
    duration: string;
}

export interface Vinyl {
    id: number;
    discogs_id: number;
    artist: string;
    title: string;
    year: number | null;
    label: string | null;
    genres: string[];
    cover_path: string | null;
    tracklist: Track[];
    spotify_album_id?: string | null;
    purchase_date: string | null;
    condition: string | null;
    notes: string | null;
    added_at: string;
    master_id: number | null;
    country: string | null;
    tags: string[];
    price_low: number | null;
    price_median: number | null;
    price_currency: string | null;
    priced_at: string | null;
    collection_ids: number[];
}

export interface CollectionGroup {
    id: number;
    name: string;
    kind: 'physical' | 'list';
    is_favorites: boolean;
    public: boolean;
    count: number;
}

export type Owned = 'exact' | 'variant' | null;

export function money(n: number | null, currency: string | null) {
    if (n === null) return '';
    try {
        return new Intl.NumberFormat('fr-FR', { style: 'currency', currency: currency ?? 'EUR' }).format(n);
    } catch {
        return `${n.toFixed(2)} ${currency ?? ''}`.trim();
    }
}

export interface Release {
    id: number;
    artist: string;
    title: string;
    year: number | null;
    label: string | null;
    genres: string[];
    cover_image: string | null;
    tracklist: Track[];
    master_id: number | null;
    owned: Owned;
}

export interface SearchResult {
    id: number;
    title: string;
    year: number | null;
    thumb: string | null;
    format: string;
    owned: Owned;
}
