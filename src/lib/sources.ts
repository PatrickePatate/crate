import type { Vinyl } from "./api";

/** Sources ouvertes dans le navigateur. Spotify est à part : piloté depuis Crate (Spotify Connect). */
export interface LinkSource {
  id: string;
  name: string;
  url: (v: Vinyl) => string;
}

const q = (v: Vinyl, suffix = "") => encodeURIComponent(`${v.artist} ${v.title}${suffix}`);

export const discogsUrl = (discogsId: number) => `https://www.discogs.com/release/${discogsId}`;

export const LINK_SOURCES: LinkSource[] = [
  { id: "youtube", name: "YouTube", url: (v) => `https://www.youtube.com/results?search_query=${q(v, " full album")}` },
  { id: "deezer", name: "Deezer", url: (v) => `https://www.deezer.com/search/${q(v)}/album` },
  { id: "apple", name: "Apple Music", url: (v) => `https://music.apple.com/search?term=${q(v)}` },
  { id: "bandcamp", name: "Bandcamp", url: (v) => `https://bandcamp.com/search?q=${q(v)}&item_type=a` },
];

export const spotifySearchUrl = (artist: string, title: string) => `https://open.spotify.com/search/${encodeURIComponent(`${artist} ${title}`)}`;
