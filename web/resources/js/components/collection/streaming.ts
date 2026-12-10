import { useEffect, useState } from 'react';

export type Provider = 'spotify' | 'deezer';
export const PROVIDERS: { id: Provider; name: string }[] = [
    { id: 'spotify', name: 'Spotify' },
    { id: 'deezer', name: 'Deezer' },
];

const KEY = 'crate-streaming';

/** Services choisis sur cet appareil (Réglages) : un seul choisi = service par défaut pour écouter. */
export function useProviders(): [Provider[], (p: Provider[]) => void] {
    const [list, setList] = useState<Provider[]>(() => {
        try {
            return (JSON.parse(localStorage.getItem(KEY) ?? '[]') as Provider[]).filter((p) => PROVIDERS.some((x) => x.id === p));
        } catch {
            return [];
        }
    });
    useEffect(() => localStorage.setItem(KEY, JSON.stringify(list)), [list]);
    return [list, setList];
}

/** Liens https : sur mobile ils ouvrent l'appli Spotify/Deezer si elle est installée. */
export function albumUrl(p: Provider, artist: string, title: string, spotifyAlbumId?: string | null): string {
    if (p === 'spotify' && spotifyAlbumId) return `https://open.spotify.com/album/${spotifyAlbumId}`;
    return searchUrl(p, `${artist} ${title}`);
}

export function searchUrl(p: Provider, q: string): string {
    const s = encodeURIComponent(q);
    return p === 'spotify' ? `https://open.spotify.com/search/${s}` : `https://www.deezer.com/search/${s}`;
}
