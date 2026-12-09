import { ref } from "vue";
import { api, type NowPlaying, type SpotifyAction, type SpotifyStatus } from "../lib/api";

export const status = ref<SpotifyStatus | null>(null);
export const nowPlaying = ref<NowPlaying | null>(null);
let timer: number | undefined;

export async function refreshStatus() {
  status.value = await api.spotifyStatus().catch(() => null);
}

export async function refreshNowPlaying() {
  if (!status.value?.connected) {
    nowPlaying.value = null;
    return;
  }
  nowPlaying.value = await api.spotifyNowPlaying().catch(() => null);
}

/** Interroge Spotify toutes les 3 s tant que l'overlay est affiché. */
export function startPolling() {
  stopPolling();
  refreshNowPlaying();
  timer = window.setInterval(refreshNowPlaying, 3000);
}

export function stopPolling() {
  window.clearInterval(timer);
}

export async function control(action: SpotifyAction) {
  await api.spotifyControl(action);
  // Laisse à Spotify le temps d'appliquer la commande avant de relire l'état.
  window.setTimeout(refreshNowPlaying, 400);
}

/** Cache l'overlay et coupe le sondage Spotify (inutile tant qu'il est invisible). */
export function hideOverlay() {
  stopPolling();
  api.hideOverlay();
}
