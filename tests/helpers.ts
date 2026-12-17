import initSqlJs from "sql.js";
import { createSqlJsDb } from "../src/db/sqljs";
import { migrate } from "../src/db/schema";
import type { Db } from "../src/db/db";
import type { FetchLike } from "../src/platform/http";

export async function memDb(): Promise<Db> {
  const SQL = await initSqlJs();
  const db = createSqlJsDb(SQL);
  await migrate(db);
  return db;
}

export interface Recorded {
  url: string;
  method: string;
  body: unknown;
}

/** Fake fetch that records requests and answers via a route function. */
export function fakeFetch(route: (url: string, init?: RequestInit) => { status?: number; json?: unknown; headers?: Record<string, string> }) {
  const calls: Recorded[] = [];
  const fn: FetchLike = async (url, init) => {
    calls.push({ url, method: init?.method ?? "GET", body: init?.body ? JSON.parse(String(init.body)) : undefined });
    const r = route(url, init);
    return new Response(JSON.stringify(r.json ?? {}), { status: r.status ?? 200, headers: r.headers });
  };
  return { fn, calls };
}
