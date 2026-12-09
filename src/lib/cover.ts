import { convertFileSrc } from "@tauri-apps/api/core";

/** URL affichable pour une pochette du cache local. */
export function coverSrc(coverPath: string | null): string | null {
  if (!coverPath) return null;
  // Aperçu Discogs (pas encore dans la collection) : pochette distante.
  return /^https?:/.test(coverPath) ? coverPath : convertFileSrc(coverPath);
}
