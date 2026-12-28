import { type ChildProcess, execFileSync, spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { type Browser, chromium, expect, type Page } from "@playwright/test";

type WindowState = Record<
  "hasSizingEdge" | "hasMaximizeBox" | "hasMinimizeBox" | "isMinimized" | "isMaximized",
  boolean
> &
  Record<"minWidth" | "minHeight", number>;

const PROGRAM = resolve("target/debug/study-app.exe");
const OWN_ADDRESS = "http://tauri.localhost/";
/** Where `/` leads to. */
export const FIRST_SCREEN = `${OWN_ADDRESS}courses`;

export async function openSettings(page: Page) {
  await page.getByRole("link", { name: "Settings", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Settings");
}

/** Refuses first, so that nothing is left behind. */
export function makeHome() {
  checkDesktop();
  return mkdtempSync(join(tmpdir(), "study-app-window-"));
}

function checkDesktop() {
  if (process.env.ON_HIDDEN_DESKTOP) return;
  throw new Error("Use `npm run test:window`, so that no window opens on the screen of the person at this PC.");
}

/** Starts the development build with data and browser files in a temporary folder. */
export const startApp = (...args: string[]) => startAppIn(makeHome(), {}, ...args);

/** The same with a folder that the test has filled, and more environment. `stop` removes the folder. */
export async function startAppIn(home: string, moreEnv: NodeJS.ProcessEnv, ...args: string[]) {
  checkDesktop();
  const port = await findFreePort();
  const phonePort = await findFreePort();
  const env = {
    ...process.env,
    STUDY_HOME: home,
    STUDY_PORT: String(phonePort), // never the one of an app that the student uses
    WEBVIEW2_USER_DATA_FOLDER: join(home, "webview"),
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    ...moreEnv,
  };
  const first = spawn(PROGRAM, args, { env, stdio: "ignore" });
  let browser: Browser | undefined;

  return {
    phonePort,

    isRunning: () => isRunning(first),

    readLog: () => readFileSync(join(home, "logs", `${new Date().toISOString().slice(0, 10)}.log`), "utf8"),

    /** The page in the window. Asks again until there is one. */
    async findPage(): Promise<Page> {
      await expect(async () => {
        browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
        expect(browser.contexts()[0]?.pages()).toHaveLength(1);
      }).toPass({ timeout: 30_000 });
      const page = browser?.contexts()[0]?.pages()[0];
      if (!page) throw new Error("the window has no page");
      await page.waitForURL(FIRST_SCREEN);
      return page;
    },

    /** Starts the program again, as the student does, and waits until this second copy has ended. */
    async startAgain(...moreArgs: string[]) {
      // It logs only once it is the one that stays. Before that, the second copy could be.
      await expect.poll(() => existsSync(join(home, "logs")), { intervals: [5], timeout: 20_000 }).toBe(true);
      const second = spawn(PROGRAM, moreArgs, { env, stdio: "ignore" });
      await expect.poll(() => isRunning(second), { timeout: 20_000 }).toBe(false);
      expect(second.exitCode).toBe(0);
    },

    /** Asks Windows, not the page. */
    findWindows: () => askWindows(first),

    /** What the X of the window does. */
    closeWindow: () => askWindows(first, "-Close"),

    /** What Windows lets a person do with the one window, and how it is now. */
    describeWindow: (): WindowState => JSON.parse(askWindows(first, "-Describe").join("")),

    /** Without the mouse. Windows doesn't hold the smallest size here, only while a person drags. */
    resizeWindow: (width: number, height: number) =>
      askWindows(first, "-Width", String(width), "-Height", String(height)),

    /** After the app restarted itself: another process, which only the program itself can still end. */
    async quitRestarted() {
      await browser?.close();
      await expect.poll(() => isRunning(first), { timeout: 20_000 }).toBe(false);
      await this.startAgain("--test-tray=quit");
    },

    async stop() {
      await browser?.close(); // only the connection
      if (isRunning(first)) {
        first.kill();
        await expect.poll(() => isRunning(first)).toBe(false);
      }
      // The browser of the window ends a moment after the program, and still writes files while it does.
      await expect(() => rmSync(home, { recursive: true, force: true })).toPass({ timeout: 20_000 });
    },
  };
}

export type App = Awaited<ReturnType<typeof startApp>>;

const isRunning = (program: ChildProcess) => program.exitCode === null && program.signalCode === null;

/** The titles of the windows that a person can see. */
function askWindows(program: ChildProcess, ...more: string[]): string[] {
  const script = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "tests/window/windows.ps1"];
  const answer = execFileSync("powershell.exe", [...script, String(program.pid), ...more], { encoding: "utf8" });
  return answer.split(/\r?\n/).filter(Boolean);
}

function findFreePort(): Promise<number> {
  return new Promise((done, fail) => {
    const server = createServer();
    server.once("error", fail);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      server.close(() => (address && typeof address === "object" ? done(address.port) : fail(new Error("no port"))));
    });
  });
}
