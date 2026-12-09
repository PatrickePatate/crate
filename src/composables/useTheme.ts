import { ref, watchEffect } from "vue";

export type Theme = "jazz" | "telemetry";
export const THEMES: Record<Theme, string> = { jazz: "Jazz (coffee table)", telemetry: "Télémétrie (cts-live)" };

const saved = localStorage.getItem("crate-theme");
export const theme = ref<Theme>(saved === "telemetry" ? "telemetry" : "jazz");

watchEffect(() => {
  document.documentElement.dataset.theme = theme.value;
  localStorage.setItem("crate-theme", theme.value);
});
