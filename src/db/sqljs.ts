import type { Database, SqlJsStatic } from "sql.js";
import type { Db } from "./db";

const norm = (params: unknown[] = []) =>
  params.map((p) => (p === undefined ? null : typeof p === "boolean" ? (p ? 1 : 0) : p)) as (
    | string
    | number
    | null
    | Uint8Array
  )[];

/** Convert $1-style placeholders to SQLite's ?1 numbered form understood by sql.js. */
const toQ = (sql: string) => sql.replace(/\$(\d+)/g, "?$1");

export function createSqlJsDb(SQL: SqlJsStatic, data?: Uint8Array, onChange?: (db: Database) => void): Db {
  const raw = new SQL.Database(data);
  return {
    async execute(sql, params) {
      raw.run(toQ(sql), norm(params));
      onChange?.(raw);
    },
    async select<T>(sql: string, params?: unknown[]) {
      const stmt = raw.prepare(toQ(sql));
      try {
        stmt.bind(norm(params));
        const rows: T[] = [];
        while (stmt.step()) rows.push(stmt.getAsObject() as T);
        return rows;
      } finally {
        stmt.free();
      }
    },
  };
}
