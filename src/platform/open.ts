import { isTauri } from "./env";

/** Open a link in the system browser (Tauri webviews don't do this for <a target=_blank>). */
export async function openExternal(url: string): Promise<void> {
  if (isTauri()) {
    const { openUrl } = await import("@tauri-apps/plugin-opener");
    await openUrl(url);
  } else {
    window.open(url, "_blank", "noopener");
  }
}
