import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test } from "@playwright/test";

/** The launcher of these tests, started once more from inside. Nothing here opens a window. */
function launch(command: string): ChildProcess {
  const script = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "tests/window/hidden-desktop.ps1", command];
  return spawn("powershell.exe", script, { stdio: "ignore", windowsHide: true });
}

test("the launcher gives back the exit code of its command, and fails if that can't start", async () => {
  for (const [command, isExpected] of [
    ['node -e "process.exit(0)"', (code: number) => code === 0],
    ['node -e "process.exit(7)"', (code: number) => code === 7],
    ["no-such-program-anywhere", (code: number) => code !== 0],
  ] as const) {
    const [code] = await once(launch(command), "exit");
    expect(isExpected(code), `${command} gave ${code}`).toBe(true);
  }
});

test("whatever the launcher started ends with it, also if it is killed", async () => {
  const folder = mkdtempSync(join(tmpdir(), "study-app-launcher-"));
  const pidFile = join(folder, "pids");
  const parent = join(folder, "parent.mjs");
  writeFileSync(
    parent,
    `import { spawn } from "node:child_process";
    import { writeFileSync } from "node:fs";
    const wait = "setTimeout(() => {}, 60_000)"; // ends by itself if this test fails
    const child = spawn(process.execPath, ["-e", wait], { detached: true, stdio: "ignore", windowsHide: true });
    writeFileSync(process.argv[2], process.pid + " " + child.pid);
    setTimeout(() => {}, 60_000);`,
  );
  const launcher = launch(`node "${parent}" "${pidFile}"`);
  await expect
    .poll(() => existsSync(pidFile) && readFileSync(pidFile, "utf8"), { timeout: 20_000 })
    .toMatch(/^\d+ \d+$/);
  const pids = readFileSync(pidFile, "utf8").split(" ").map(Number);
  expect(pids.map(isAlive)).toEqual([true, true]);

  launcher.kill();
  await expect.poll(() => pids.map(isAlive)).toEqual([false, false]);
  rmSync(folder, { recursive: true });
});

function isAlive(pid: number) {
  try {
    return process.kill(pid, 0); // 0 only asks
  } catch {
    return false;
  }
}
