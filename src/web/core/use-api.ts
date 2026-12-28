import { useEffect, useState } from "react";
import { explain, readApi } from "./call-api.ts";

const REFRESH_EVERY_MS = 60_000;

export type Loaded<T> = {
  loading: boolean;
  /** Stays while a later read fails. `loadedAt` says how old it is. */
  data?: T;
  loadedAt?: Date;
  /** Why the last read failed, in words for the student. */
  error?: string;
};

const LOADING = { loading: true };
const loaders = new Set<() => Promise<void>>();

/** Reads everything on the screen again, after a change or when the student asks for it. */
export async function refreshAll(): Promise<void> {
  await Promise.all(Array.from(loaders, (load) => load()));
}

/** What a route gives, read again every 60 seconds while the screen is shown, and when it is shown again. */
export function useApi<T>(path: string): Loaded<T> {
  const [loaded, setLoaded] = useState<Loaded<T>>(LOADING);

  useEffect(() => {
    let lastRead = 0;
    const load = async () => {
      const read = ++lastRead;
      const result = await readApi<T>(path).then(
        (data) => ({ data, loadedAt: new Date(), error: undefined }),
        (error: unknown) => ({ error: explain(error) }),
      );
      // A slow answer never replaces a newer one, nor that of another path.
      if (read === lastRead) setLoaded((before) => ({ ...before, ...result, loading: false }));
    };
    const loadIfShown = () => {
      if (!document.hidden) void load();
    };
    setLoaded(LOADING);
    void load();
    loaders.add(load);
    const timer = setInterval(loadIfShown, REFRESH_EVERY_MS);
    document.addEventListener("visibilitychange", loadIfShown);
    return () => {
      lastRead++;
      loaders.delete(load);
      clearInterval(timer);
      document.removeEventListener("visibilitychange", loadIfShown);
    };
  }, [path]);

  return loaded;
}
