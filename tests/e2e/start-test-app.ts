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
  let program = await startProgram(caller, home);

  return {
    home,
    get address() {
      return program.address;
    },

    /** What the fake platform only notes: the program ends and starts again, at another address. */
    async restart() {
      await program.stop();
      program = await startProgram(caller, home);
    },

    /** Moves the clock, and lets the jobs look at it. */
    async moveClock(now: string) {
      const answer = await post(`${program.address}/test/clock`, now);
      if (!answer.ok) throw new Error(`the clock didn't move: ${await answer.text()}`);
    },

    /** The address of the made-up Canvas. */
    async findCanvas() {
      return (await fetch(`${program.address}/test/canvas`)).text();
    },

    /** The professor moves the essay of BIO 101. Nobody tells the app. */
    async moveEssay(dueAt: string) {
      await post(`${program.address}/test/canvas`, dueAt);
    },

    /** Somebody opens the app's address on a phone. Gives back the status that the guard answers with. */
    async knock(login: string, host: string) {
      return (await post(`${program.address}/test/visit`, { login, host })).status;
    },

    async stop() {
      await program.stop();
      rmSync(home, { recursive: true, force: true });
    },
  };
}

async function startProgram(caller: "window" | "phone", home: string) {
  const env = { ...process.env, STUDY_HOME: home };
  const program = spawn(PROGRAM, ["--as", caller], { env, stdio: ["ignore", "pipe", "inherit"] });
  const ended = once(program, "exit");
  const [address] = await Promise.race([
    once(createInterface(program.stdout), "line"),
    ended.then(([code]) => Promise.reject(new Error(`test-app ended with ${code}`))),
  ]);
  return {
    address: String(address),
    async stop() {
      program.kill();
      await ended;
    },
  };
}

const post = (address: string, body: unknown) =>
  fetch(address, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });

export type TestApp = Awaited<ReturnType<typeof startTestApp>>;
