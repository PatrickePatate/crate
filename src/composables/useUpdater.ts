import { shallowRef } from "vue";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

/** Mise à jour disponible (null = à jour ou pas encore vérifié). */
export const pending = shallowRef<Update | null>(null);

export async function checkForUpdate(): Promise<Update | null> {
  pending.value = await check();
  return pending.value;
}

export async function installUpdate() {
  await pending.value?.downloadAndInstall();
  await relaunch();
}
