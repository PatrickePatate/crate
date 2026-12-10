import { api, type PlayInfo } from "../lib/api";

/** "Écouté il y a 3 jours · 12 écoutes", ou null sans serveur / sans écoute. */
export async function playSummary(id: number): Promise<string | null> {
  const info: PlayInfo | null = await api.vinylPlays(id).catch(() => null);
  if (!info?.count || !info.last_played_at) return null;
  return `Écouté ${ago(info.last_played_at)} · ${info.count} écoute${info.count > 1 ? "s" : ""}`;
}

export function ago(iso: string): string {
  const days = Math.floor((Date.now() - new Date(iso.replace(" ", "T")).getTime()) / 86_400_000);
  return days < 1 ? "aujourd'hui" : days === 1 ? "hier" : `il y a ${days} jours`;
}
