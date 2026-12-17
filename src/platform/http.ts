import { isTauri } from "./env";

export type FetchLike = (url: string, init?: RequestInit) => Promise<Response>;

/**
 * Inside Tauri, requests go through the Rust HTTP plugin, so Canvas's lack of
 * CORS headers doesn't matter. In a browser preview we fall back to window.fetch
 * (works against the local mock server, which sends CORS headers).
 */
export const httpFetch: FetchLike = async (url, init) => {
  if (isTauri()) {
    const { fetch } = await import("@tauri-apps/plugin-http");
    return fetch(url, init);
  }
  return fetch(url, init);
};
