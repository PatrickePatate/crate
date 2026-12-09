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
    purchase_date: string | null;
    condition: string | null;
    notes: string | null;
    added_at: string;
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
}

export interface SearchResult {
    id: number;
    title: string;
    year: number | null;
    thumb: string | null;
    format: string;
}
