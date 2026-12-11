import { invoke } from "@tauri-apps/api/core";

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
  spotify_album_id: string | null;
  purchase_date: string | null;
  condition: string | null;
  notes: string | null;
  added_at: string;
  /** Collections du serveur qui contiennent le disque (absent hors connexion). */
  collection_ids?: number[];
}

export interface CollectionInfo {
  id: number;
  name: string;
  kind: "physical" | "list";
  is_favorites: boolean;
  count: number;
}

export interface DiscogsSearchResult {
  id: number;
  title: string;
  year: number | null;
  label: string | null;
  thumb: string | null;
  cover_image: string | null;
  format: string;
}

export type SortKey = "artist" | "year" | "added_at";

export interface DiscogsRelease {
  id: number;
  artist: string;
  title: string;
  year: number | null;
  label: string | null;
  genres: string[];
  cover_image: string | null;
  tracklist: Track[];
}

export interface VinylFilters {
  search?: string;
  artist?: string | null;
  decade?: number | null;
  genre?: string | null;
  /** Filtré côté client : le serveur ne le reçoit pas. */
  collection?: number | null;
  sort?: SortKey;
}

export interface NewVinyl {
  discogs_id: number;
  purchase_date?: string | null;
  condition?: string | null;
  notes?: string | null;
}

export interface VinylUpdate {
  artist?: string;
  title?: string;
  year?: number | null;
  label?: string | null;
  purchase_date?: string | null;
  condition?: string | null;
  notes?: string | null;
}

export interface Settings {
  discogs_token_set: boolean;
  shortcut: string | null;
  shortcut_managed_by_desktop: boolean;
}

export interface SpotifyStatus {
  client_id_set: boolean;
  /** Client ID perso enregistré (prime sur celui du serveur). */
  own_client_id: boolean;
  connected: boolean;
  redirect_uri: string;
}

export interface DeezerStatus {
  app_id_set: boolean;
  connected: boolean;
  redirect_uri: string;
}

export interface DeezerAlbum {
  id: string;
  name: string;
  artist: string;
  image: string | null;
  total_tracks: number;
}

export interface LikedTrack {
  uri: string;
  title: string;
  artist: string;
  image: string | null;
}

export interface SpotifyAlbum {
  id: string;
  name: string;
  artist: string;
  year: number | null;
  image: string | null;
  total_tracks: number;
}

export interface NowPlaying {
  is_playing: boolean;
  track: string;
  artist: string;
  album: string;
  album_id: string | null;
  image: string | null;
  progress_ms: number;
  duration_ms: number;
  device: string | null;
  /** "spotify", ou "system" quand c'est un autre lecteur du bureau. */
  source: "spotify" | "system";
}

export type SpotifyAction = "pause" | "resume" | "next" | "previous";

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  setDiscogsToken: (token: string) => invoke<void>("set_discogs_token", { token }),
  setShortcut: (accel: string) => invoke<void>("set_shortcut", { accel }),
  hideOverlay: () => invoke<void>("hide_overlay"),
  getAutostart: () => invoke<boolean>("get_autostart"),
  setAutostart: (enabled: boolean) => invoke<void>("set_autostart", { enabled }),
  getServer: () => invoke<{ url: string | null }>("get_server"),
  setServer: (url: string, token: string) => invoke<void>("set_server", { url, token }),
  remoteConnect: (url: string) => invoke<void>("remote_connect", { url }),
  disconnectServer: () => invoke<void>("disconnect_server"),
  pushLocalToServer: () => invoke<number>("push_local_to_server"),
  spotifyStatus: () => invoke<SpotifyStatus>("spotify_status"),
  setSpotifyClientId: (clientId: string) => invoke<void>("set_spotify_client_id", { clientId }),
  deezerStatus: () => invoke<DeezerStatus>("deezer_status"),
  setDeezerCredentials: (appId: string, secret: string) => invoke<void>("set_deezer_credentials", { appId, secret }),
  deezerConnect: () => invoke<void>("deezer_connect"),
  deezerDisconnect: () => invoke<void>("deezer_disconnect"),
  deezerFindAlbums: (id: number) => invoke<DeezerAlbum[]>("deezer_find_albums", { id }),
  deezerOpen: (id: number, albumId: string | null = null) => invoke<void>("deezer_open", { id, albumId }),
  spotifyConnect: () => invoke<void>("spotify_connect"),
  spotifyDisconnect: () => invoke<void>("spotify_disconnect"),
  spotifyFindAlbums: (id: number) => invoke<SpotifyAlbum[]>("spotify_find_albums", { id }),
  /** track : position de la piste dans l'album (0 = première) */
  spotifyPlay: (id: number, track: number | null = null) => invoke<Vinyl>("spotify_play", { id, track }),
  recentPlays: (limit = 20) => invoke<Play[]>("recent_plays", { limit }),
  vinylPlays: (id: number) => invoke<PlayInfo | null>("vinyl_plays", { id }),
  listCollections: () => invoke<CollectionInfo[]>("list_collections"),
  createCollection: (name: string, kind: "physical" | "list") => invoke<CollectionInfo[]>("create_collection", { name, kind }),
  setVinylCollections: (id: number, collectionIds: number[]) => invoke<Vinyl>("set_vinyl_collections", { id, collectionIds }),
  spotifyLiked: () => invoke<LikedTrack[]>("spotify_liked"),
  spotifyPlayUri: (uri: string) => invoke<void>("spotify_play_uri", { uri }),
  spotifyControl: (action: SpotifyAction) => invoke<void>("spotify_control", { action }),
  getSocialStatus: () => invoke<SocialStatus | null>("get_social_status"),
  setSocialStatus: (s: Partial<SocialStatus>) => invoke<SocialStatus>("set_social_status", { incognito: s.incognito ?? null, dnd: s.dnd ?? null }),
  listFriends: () => invoke<Friend[]>("list_friends"),
  getMessages: (handle: string, after: number | null = null) => invoke<ChatMessage[]>("get_messages", { handle, after }),
  sendMessage: (handle: string, body: string | null, recommendation: Recommendation | null = null) =>
    invoke<ChatMessage>("send_message", { handle, body, recommendation }),
  spotifyNowPlaying: () => invoke<NowPlaying | null>("spotify_now_playing"),
  discogsSearch: (query: string) => invoke<DiscogsSearchResult[]>("discogs_search", { query }),
  discogsRelease: (id: number) => invoke<DiscogsRelease>("discogs_release", { id }),
  discogsSearchBarcode: (barcode: string) => invoke<DiscogsSearchResult[]>("discogs_search_barcode", { barcode }),
  /** Renvoie le nombre de disques importés ; progression via l'évènement "import-progress". */
  importDiscogsCollection: () => invoke<number>("import_discogs_collection"),
  addVinyl: (input: NewVinyl) => invoke<Vinyl>("add_vinyl", { input }),
  listVinyls: (filters: VinylFilters = {}) => invoke<Vinyl[]>("list_vinyls", { filters }),
  getVinyl: (id: number) => invoke<Vinyl | null>("get_vinyl", { id }),
  updateVinyl: (id: number, update: VinylUpdate) => invoke<Vinyl | null>("update_vinyl", { id, update }),
  deleteVinyl: (id: number) => invoke<boolean>("delete_vinyl", { id }),
  setSpotifyAlbum: (id: number, albumId: string | null) =>
    invoke<Vinyl | null>("set_spotify_album", { id, albumId }),
};

export interface Play {
  id: number;
  vinyl_id: number;
  played_at: string;
  source: string;
}

export interface PlayInfo {
  count: number;
  last_played_at: string | null;
  recent: Play[];
}

export interface SocialStatus {
  incognito: boolean;
  dnd: boolean;
}

export interface Friend {
  handle: string;
  name: string;
  avatar_url: string | null;
  dnd: boolean;
  unread: number;
  listening: { artist: string; title: string; album: string | null; source: string; at: string } | null;
}

export interface Recommendation {
  artist: string;
  title: string;
  album?: string | null;
  discogs_id?: number | null;
  cover_url?: string | null;
  spotify_url?: string | null;
  note?: string | null;
}

export interface ChatMessage {
  id: number;
  from_me: boolean;
  body: string | null;
  recommendation: Recommendation | null;
  created_at: string;
}
