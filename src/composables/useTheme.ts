import { ref, watch, watchEffect } from "vue";
import { invoke } from "@tauri-apps/api/core";

export type Theme = "jazz" | "telemetry" | "shadcn";
export const THEMES: Record<Theme, string> = { jazz: "Jazz (coffee table)", telemetry: "Télémétrie (cts-live)", shadcn: "shadcn/ui (zinc)" };

const isTheme = (t: unknown): t is Theme => typeof t === "string" && t in THEMES;

const saved = localStorage.getItem("crate-theme");
export const theme = ref<Theme>(isTheme(saved) ? saved : "jazz");

watchEffect(() => {
  document.documentElement.dataset.theme = theme.value;
  localStorage.setItem("crate-theme", theme.value);
});

// Connecté à un serveur Crate, le thème suit le compte (le même sur la page web).
let fromServer = false;
export async function syncThemeFromServer() {
  const remote = await invoke<string | null>("server_theme").catch(() => null);
  if (isTheme(remote) && remote !== theme.value) {
    fromServer = true;
    theme.value = remote;
  }
}

watch(theme, (t) => {
  if (fromServer) {
    fromServer = false;
    return;
  }
  invoke("set_server_theme", { theme: t }).catch(() => {});
});

void syncThemeFromServer();
