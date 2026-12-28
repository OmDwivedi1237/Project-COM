import { expect, type Page, test } from "@playwright/test";
import type { callApi as CallApi } from "../../src/web/core/call-api.ts";
import { type App, OWN_ADDRESS, startApp } from "./start-app.ts";

declare global {
  interface Window {
    callApi: typeof CallApi; // only in a build with `--mode window-test`
    wasRun?: boolean;
  }
}

const TITLE = "Project COM (development)";
/** The yellow dot of `/api/test/picture`. */
const PICTURE = Buffer.from("47494638396101000100800000f2c04e0000002c00000000010001000002024401003b", "hex");
let app: App;

test.afterEach(() => app.stop());

test.describe("the open window", () => {
  let page: Page;

  test.beforeEach(async () => {
    app = await startApp();
    page = await app.findPage();
  });

  test("shows a value that Rust read from the database", async () => {
    await expect(page.locator("time")).toHaveText(/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/);
    expect(page.url()).toBe(OWN_ADDRESS);
    expect(app.findWindows()).toEqual([TITLE]);
  });

  test("gets an error, a picture and an upload through the envelope unchanged", async () => {
    const error = await page.evaluate(async () => {
      const answer = await window.callApi("/api/test/error");
      return { status: answer.status, type: answer.headers.get("content-type"), body: await answer.json() };
    });
    expect(error).toEqual({
      status: 400,
      type: "application/json",
      body: { error: { code: "bad_request", message: "The café is closed. Try again tomorrow." } },
    });

    const picture = await page.evaluate(async () => {
      const answer = await window.callApi("/api/test/picture");
      const blob = await answer.blob();
      const image = new Image();
      image.src = URL.createObjectURL(blob);
      await image.decode();
      return { status: answer.status, type: blob.type, bytes: [...(await blob.bytes())], width: image.naturalWidth };
    });
    expect(picture).toEqual({ status: 200, type: "image/gif", bytes: [...PICTURE], width: 1 });

    const upload = await page.evaluate(async () => {
      const answer = await window.callApi("/api/test/upload", {
        method: "POST",
        headers: { "Content-Type": "application/x-made-up", "X-File-Name": encodeURIComponent("Übung 3.pdf") },
        body: Uint8Array.from({ length: 256 }, (_, index) => index),
      });
      return { status: answer.status, body: await answer.json() };
    });
    expect(upload).toEqual({
      status: 200,
      body: {
        content_type: "application/x-made-up",
        file_name: encodeURIComponent("Übung 3.pdf"),
        bytes: Array.from({ length: 256 }, (_, index) => index),
      },
    });
  });

  test("still answers after a request panicked", async () => {
    const read = (path: string) =>
      page.evaluate(async (path) => {
        const answer = await window.callApi(path);
        return { status: answer.status, body: await answer.json() };
      }, path);
    const panicked = await read("/api/test/panic");
    expect(panicked).toMatchObject({ status: 500, body: { error: { code: "internal" } } });
    const next = await read("/api/health");
    expect(next).toMatchObject({ status: 200, body: { last_tick_at: expect.any(String) } });
  });

  test("refuses an address that doesn't begin with /api/", async () => {
    for (const path of ["/index.html", "api/health", "/apis", "https://example.com/api/health"]) {
      const answer = await page.evaluate(async (path) => {
        // Straight to the command, since callApi is not what protects it.
        const internals = (window as unknown as { __TAURI_INTERNALS__: { invoke: typeof import("@tauri-apps/api/core").invoke } })
          .__TAURI_INTERNALS__;
        const headers = { "X-Method": "GET", "X-Path": path };
        const bytes = await internals.invoke<ArrayBuffer>("api", new Uint8Array(), { headers });
        return new TextDecoder().decode(bytes.slice(4));
      }, path);
      expect(answer, path).toContain('"status":400');
      expect(answer, path).toContain('"code":"bad_request"');
    }
  });

  test("runs no script that stands in the page", async () => {
    const result = await page.evaluate(async () => {
      const refused: string[] = [];
      document.addEventListener("securitypolicyviolation", (event) => refused.push(event.violatedDirective));
      const script = document.createElement("script");
      script.textContent = "window.wasRun = true";
      document.body.append(script);
      await new Promise((done) => setTimeout(done, 500));
      return { refused, wasRun: window.wasRun };
    });
    expect(result).toEqual({ refused: ["script-src-elem"], wasRun: undefined });
  });

  test("never goes to another address, and opens no second window", async () => {
    const outside = "https://example.com/";
    for (const target of ["_self", "_blank"]) {
      await page.evaluate(
        ([href, target]) => {
          const link = document.createElement("a");
          Object.assign(link, { href, target, textContent: target });
          document.body.append(link);
        },
        [outside, target] as const,
      );
      await page.getByRole("link", { name: target }).click();
    }
    await page.evaluate((href) => window.open(href), outside);
    await page.evaluate((href) => location.assign(href), outside);
    await page.waitForTimeout(1500);

    expect(page.url()).toBe(OWN_ADDRESS);
    expect(page.context().pages()).toHaveLength(1);
    await expect(page.locator("time")).toBeVisible();
  });
});

test("the app goes on without its window, and a second start opens it again", async () => {
  app = await startApp();
  await (await app.findPage()).locator("time").waitFor();

  const closed_at = Date.now();
  expect(app.closeWindow()).toEqual([TITLE]);
  await expect.poll(app.findWindows).toEqual([]);
  await new Promise((done) => setTimeout(done, 62_000)); // the job ticks once a minute
  expect(app.isRunning()).toBe(true);
  expect(app.findWindows()).toEqual([]);

  const opened_at = Date.now();
  await app.startAgain();
  await expect.poll(app.findWindows).toEqual([TITLE]);
  const last_tick = await (await app.findPage()).locator("time").textContent();
  expect(Date.parse(last_tick ?? "")).toBeGreaterThan(closed_at);
  expect(Date.parse(last_tick ?? "")).toBeLessThan(opened_at);
});

test("started with --hidden there is no window, and the tray's Open and Quit do what they say", async () => {
  app = await startApp("--hidden");
  await new Promise((done) => setTimeout(done, 4_000));
  expect(app.isRunning()).toBe(true);
  expect(app.findWindows()).toEqual([]);

  // Nobody can click the tray in a test, so a second start hands the same names to the tray's handler.
  await app.startAgain("--test-tray=open");
  await expect((await app.findPage()).locator("time")).toBeVisible();
  expect(app.closeWindow()).toEqual([TITLE]);
  await expect.poll(app.findWindows).toEqual([]);

  await app.startAgain("--test-tray=quit");
  await expect.poll(app.isRunning, { timeout: 10_000 }).toBe(false);
});
