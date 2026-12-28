import { expect, type Page, test } from "@playwright/test";
import { type App, openSettings, startApp } from "./start-app.ts";

let app: App;
let page: Page;

test.beforeEach(async () => {
  app = await startApp();
  page = await app.findPage();
});

test.afterEach(() => app.stop());

/** The page gets this answer for one path, instead of asking the app. What it sent is in `asked`. */
const answerInPage = (path: string, json = "") =>
  page.evaluate(
    ([path, json]) => {
      const asked: string[] = [];
      const realFetch = window.fetch;
      Object.assign(window, { asked });
      window.fetch = async (...call) => {
        const headers = new Headers(call[1]?.headers);
        if (headers.get("X-Path") !== path) return realFetch(...call);
        asked.push(new TextDecoder().decode(call[1]?.body as Uint8Array<ArrayBuffer>));
        const head = '{"status":200,"content_type":null}';
        const answer = Uint8Array.from([0, 0, 0, head.length, ...new TextEncoder().encode(head + json)]);
        return new Response(answer, {
          headers: { "Tauri-Response": "ok", "Content-Type": "application/octet-stream" },
        });
      };
    },
    [path, json] as const,
  );

test("the three buttons of the title bar do what they say", async () => {
  await page.getByRole("button", { name: "Maximize" }).click();
  await expect.poll(() => app.describeWindow().isMaximized).toBe(true);
  await page.getByRole("button", { name: "Restore" }).click();
  await expect.poll(() => app.describeWindow().isMaximized).toBe(false);
  await expect(page.getByRole("button", { name: "Maximize" })).toBeVisible();

  await page.getByRole("button", { name: "Minimize" }).click();
  await expect.poll(() => app.describeWindow().isMinimized).toBe(true);
  await app.startAgain(); // brings it back
  await expect.poll(() => app.describeWindow().isMinimized).toBe(false);

  await page.getByRole("button", { name: "Close" }).click();
  await expect.poll(app.findWindows).toEqual([]);
  expect(app.isRunning()).toBe(true);
});

test("the title bar is there to drag by, but not its buttons, and a double click maximizes", async () => {
  // Pressed only in the page, never with the mouse of the PC: Windows would go on dragging with the real one.
  const asked = await page.evaluate(() => {
    const asked: string[] = [];
    const realFetch = window.fetch;
    window.fetch = async (address) => {
      asked.push(decodeURIComponent(String(address)));
      return new Response("null", { headers: { "Tauri-Response": "ok", "Content-Type": "application/json" } });
    };
    for (const part of [".titlebar", ".app-name", "[aria-label=Close]", "[aria-label=Close] svg", "h1"]) {
      asked.push(part);
      const press = new MouseEvent("mousedown", { bubbles: true, composed: true, button: 0, detail: 1 });
      document.querySelector(part)?.dispatchEvent(press);
    }
    window.fetch = realFetch;
    return asked;
  });
  const drag = "http://ipc.localhost/plugin:window|start_dragging";
  expect(asked).toEqual([".titlebar", drag, ".app-name", drag, "[aria-label=Close]", "[aria-label=Close] svg", "h1"]);

  await page.evaluate(() => {
    const press = new MouseEvent("mousedown", { bubbles: true, composed: true, button: 0, detail: 2 });
    document.querySelector(".titlebar")?.dispatchEvent(press);
  });
  await expect.poll(() => app.describeWindow().isMaximized).toBe(true);
});

test("without its frame a person can still size the window, down to 640 by 560", async () => {
  const { minWidth, minHeight, ...state } = app.describeWindow();
  expect(state).toEqual({
    hasSizingEdge: true,
    hasMaximizeBox: true,
    hasMinimizeBox: true,
    isMinimized: false,
    isMaximized: false,
  });
  app.resizeWindow(minWidth, minHeight);
  // Up to what is lost by rounding at a scale like 125 percent.
  const readDifference = () =>
    page.evaluate(() => Math.max(Math.abs(window.innerWidth - 640), Math.abs(window.innerHeight - 560)));
  await expect.poll(readDifference).toBeLessThanOrEqual(2);
  await expect(page.getByRole("button", { name: "Close" })).toBeInViewport({ ratio: 1 });
  await expect(page.getByRole("link", { name: "Settings" })).toBeInViewport({ ratio: 1 });
});

test("the window gets no permission besides the five of its title bar", async () => {
  const answers = await page.evaluate(async () => {
    const { invoke } = (
      window as unknown as { __TAURI_INTERNALS__: { invoke: (command: string, more?: object) => Promise<unknown> } }
    ).__TAURI_INTERNALS__;
    const commands = ["window|set_title", "window|destroy", "window|set_size", "event|emit", "opener|open_url"];
    return Promise.all(
      commands.map((name) =>
        invoke(`plugin:${name}`, { url: "" }).then(
          () => `${name} worked`,
          (error) => String(error),
        ),
      ),
    );
  });
  for (const answer of answers) expect(answer).toContain("not allowed");
});

test("an outside link asks the app to open it, and opens nothing in the window", async () => {
  await openSettings(page);
  const url = page.url();
  await answerInPage("/api/open"); // or the test would open the real browser of this PC
  const link = page.getByRole("link", { name: /Tailscale/ });
  await link.click();
  const readAsked = () => page.evaluate(() => (window as unknown as { asked: string[] }).asked);
  await expect.poll(readAsked).toEqual([JSON.stringify({ url: await link.getAttribute("href") })]);
  expect(page.url()).toBe(url);
  expect(page.context().pages()).toHaveLength(1);
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("a screen that breaks leaves the title bar, and can be loaded again", async () => {
  await openSettings(page);
  await answerInPage("/api/settings", '{"phone":{"is_on":true}}');
  await page.evaluate(() => document.dispatchEvent(new Event("visibilitychange")));
  await expect(page.getByRole("alert")).toContainText("This screen stopped working.");
  await expect(page.getByRole("button", { name: "Close" })).toBeVisible();
  await page.getByRole("button", { name: "Load again" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Settings");
  await expect(page.getByRole("button", { name: "Turn on", exact: true })).toBeVisible();
});
