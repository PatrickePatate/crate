import { convertFileSrc } from "@tauri-apps/api/core";

/** URL affichable pour une pochette du cache local. */
export function coverSrc(coverPath: string | null): string | null {
  return coverPath ? convertFileSrc(coverPath) : null;
}
