import { isTauri } from "./env";

/**
 * Secrets (Canvas token, LLM key) go to the OS keychain via Rust commands.
 * Browser preview mode only: falls back to localStorage, which is NOT secure.
 */
export type SecretKey = "canvas_token" | "llm_api_key";

const devKey = (k: string) => `dev-secret:${k}`;

export async function getSecret(key: SecretKey): Promise<string | null> {
  if (isTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return (await invoke<string | null>("secret_get", { key })) ?? null;
  }
  return localStorage.getItem(devKey(key));
}

export async function setSecret(key: SecretKey, value: string): Promise<void> {
  if (isTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    if (value) await invoke("secret_set", { key, value });
    else await invoke("secret_delete", { key });
    return;
  }
  if (value) localStorage.setItem(devKey(key), value);
  else localStorage.removeItem(devKey(key));
}
