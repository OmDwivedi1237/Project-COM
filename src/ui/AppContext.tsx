import { createContext, useCallback, useContext, useState, type ReactNode } from "react";
import type { Db } from "../db/db";
import { loadConfig, type AppConfig } from "../lib/config";
import type { ChangeResult } from "../app/actions";

export interface Toast {
  id: number;
  text: string;
  kind: "info" | "error";
}

interface Ctx {
  db: Db;
  cfg: AppConfig;
  reloadCfg: () => Promise<AppConfig>;
  /** Bumped after any data change so screens reload. */
  version: number;
  bump: () => void;
  toasts: Toast[];
  toast: (text: string, kind?: Toast["kind"]) => void;
  busy: string | null;
  setBusy: (s: string | null) => void;
  /** Run an action with a busy label; errors become toasts; data reloads afterwards. */
  run: <T>(label: string, fn: () => Promise<T>) => Promise<T | undefined>;
}

const AppCtx = createContext<Ctx | null>(null);

export function AppProvider({ db, initialCfg, children }: { db: Db; initialCfg: AppConfig; children: ReactNode }) {
  const [cfg, setCfg] = useState(initialCfg);
  const [version, setVersion] = useState(0);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [busy, setBusy] = useState<string | null>(null);

  const bump = useCallback(() => setVersion((v) => v + 1), []);
  const toast = useCallback((text: string, kind: Toast["kind"] = "info") => {
    const id = Date.now() + Math.random();
    setToasts((t) => [...t, { id, text, kind }]);
    setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), kind === "error" ? 9000 : 5000);
  }, []);
  const reloadCfg = useCallback(async () => {
    const c = await loadConfig(db);
    setCfg(c);
    return c;
  }, [db]);
  const run = useCallback(
    async <T,>(label: string, fn: () => Promise<T>) => {
      setBusy(label);
      try {
        return await fn();
      } catch (e) {
        toast((e as Error).message || String(e), "error");
        return undefined;
      } finally {
        setBusy(null);
        bump();
      }
    },
    [bump, toast],
  );

  return (
    <AppCtx.Provider value={{ db, cfg, reloadCfg, version, bump, toasts, toast, busy, setBusy, run }}>
      {children}
    </AppCtx.Provider>
  );
}

export function useApp(): Ctx {
  const c = useContext(AppCtx);
  if (!c) throw new Error("useApp outside AppProvider");
  return c;
}

/** One-line summary of a re-plan for toasts. */
export function describeChange(c: ChangeResult): string {
  const parts = [`Plan: ${c.replan.total} upcoming blocks (+${c.replan.added.length} / −${c.replan.removed.length}${c.replan.full ? ", rebuilt" : ""})`];
  if (c.replan.unfit.length) parts.push(`⚠ ${c.replan.unfit.length} task(s) don't fit before their deadline`);
  if (c.notify) {
    if (c.notify.sent || c.notify.cancelled) parts.push(`phone: ${c.notify.sent} scheduled, ${c.notify.cancelled} cancelled`);
    if (c.notify.errors.length) parts.push(`phone error: ${c.notify.errors[0]}`);
  }
  return parts.join(" · ");
}
