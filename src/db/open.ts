import type { Db } from "./db";
import { isTauri } from "../platform/env";
import { migrate } from "./schema";

let dbPromise: Promise<Db> | null = null;

/** Opens the app database once: real SQLite in Tauri, sql.js (persisted to localStorage) in a browser. */
export function getDb(): Promise<Db> {
  dbPromise ??= (async () => {
    const db = isTauri() ? await openTauri() : await openBrowser();
    await migrate(db);
    return db;
  })();
  return dbPromise;
}

async function openTauri(): Promise<Db> {
  const { default: Database } = await import("@tauri-apps/plugin-sql");
  const conn = await Database.load("sqlite:project-com.db");
  return {
    async execute(sql, params) {
      await conn.execute(sql, params ?? []);
    },
    select: (sql, params) => conn.select(sql, params ?? []),
  };
}

const LS_KEY = "dev-db";

async function openBrowser(): Promise<Db> {
  const [{ default: initSqlJs }, { default: wasmUrl }, { createSqlJsDb }] = await Promise.all([
    import("sql.js"),
    import("sql.js/dist/sql-wasm.wasm?url"),
    import("./sqljs"),
  ]);
  const SQL = await initSqlJs({ locateFile: () => wasmUrl });
  const saved = localStorage.getItem(LS_KEY);
  const data = saved ? Uint8Array.from(atob(saved), (c) => c.charCodeAt(0)) : undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  return createSqlJsDb(SQL, data, (raw) => {
    clearTimeout(timer);
    timer = setTimeout(() => {
      const bytes = raw.export();
      let s = "";
      for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
      localStorage.setItem(LS_KEY, btoa(s));
    }, 300);
  });
}
