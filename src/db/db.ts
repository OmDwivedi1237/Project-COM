/**
 * Minimal DB interface shared by the Tauri SQLite plugin and sql.js (browser
 * preview + tests). SQL uses $1, $2 ... placeholders (tauri-plugin-sql style).
 */
export interface Db {
  execute(sql: string, params?: unknown[]): Promise<void>;
  select<T = Record<string, unknown>>(sql: string, params?: unknown[]): Promise<T[]>;
}
