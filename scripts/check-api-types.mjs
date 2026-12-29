// Fails if src/web/api-types isn't exactly what Rust generates now. Changes nothing there.
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";

const saved = "src/web/api-types";
const fresh = resolve("target/api-types");

rmSync(fresh, { recursive: true, force: true });
const cargo = ["test", "--quiet", "--package", "rules", "--package", "engine", "--lib", "export_bindings"];
const run = spawnSync("cargo", cargo, { encoding: "utf8", env: { ...process.env, TS_RS_EXPORT_DIR: fresh } });
if (run.status !== 0) {
  console.error(run.error ?? run.stdout + run.stderr);
  process.exit(1);
}

const list = (folder) => (existsSync(folder) ? readdirSync(folder, { recursive: true, encoding: "utf8" }) : []);
const isSame = (name) =>
  existsSync(join(saved, name)) &&
  existsSync(join(fresh, name)) &&
  readFileSync(join(saved, name), "utf8") === readFileSync(join(fresh, name), "utf8");
const stale = [...new Set([...list(saved), ...list(fresh)])].filter((name) => name.endsWith(".ts") && !isSame(name));

if (list(fresh).length === 0) {
  console.error("Rust generated no types at all, so something is wrong with this check.");
  process.exit(1);
}
if (stale.length > 0) {
  console.error(`${saved} is not what Rust generates now: ${stale.join(", ")}`);
  console.error("Run `npm test`, which writes the types, delete those that Rust no longer has, and commit them.");
  process.exit(1);
}
