import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";

const PROGRAM = resolve("target/debug/test-app.exe");

/** Starts the engine with fakes and a clock that stands still, with its data in a temporary folder. */
export async function startTestApp(caller: "window" | "phone") {
  const home = mkdtempSync(join(tmpdir(), "study-app-e2e-"));
  const env = { ...process.env, STUDY_HOME: home };
  const program = spawn(PROGRAM, ["--as", caller], { env, stdio: ["ignore", "pipe", "inherit"] });
  const ended = once(program, "exit");
  const [address] = await Promise.race([
    once(createInterface(program.stdout), "line"),
    ended.then(([code]) => Promise.reject(new Error(`test-app ended with ${code}`))),
  ]);

  return {
    address: String(address),

    /** Moves the clock, and lets the jobs look at it. */
    async moveClock(now: string) {
      const answer = await fetch(`${address}/test/clock`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(now),
      });
      if (!answer.ok) throw new Error(`the clock didn't move: ${await answer.text()}`);
    },

    async stop() {
      program.kill();
      await ended;
      rmSync(home, { recursive: true, force: true });
    },
  };
}

export type TestApp = Awaited<ReturnType<typeof startTestApp>>;
