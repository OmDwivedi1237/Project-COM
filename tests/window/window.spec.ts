import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { request } from "node:http";
import { join } from "node:path";
import { expect, type Page, test } from "@playwright/test";
import type { callApi as CallApi } from "../../src/web/core/call-api.ts";
import development from "../../src-tauri/tauri.dev.conf.json" with { type: "json" };
import { type App, FIRST_SCREEN, makeHome, openSettings, startApp, startAppIn } from "./start-app.ts";

declare global {
  interface Window {
    callApi: typeof CallApi; // only in a build with `--mode window-test`
    wasRun?: boolean;
  }
}

/** Where `invoke` really is, for calls that go around `callApi`. */
type Internals = { __TAURI_INTERNALS__: { invoke: typeof import("@tauri-apps/api/core").invoke } };

const TITLE = development.productName;
const PHONE = { login: "sam@example.com", host: "made-up-pc.tail0000.ts.net" };
/** The yellow dot of `/api/test/picture`. */
const PICTURE = Buffer.from("47494638396101000100800000f2c04e0000002c00000000010001000002024401003b", "hex");
let app: App;

/** As Tailscale Serve passes on a request of the phone. */
function askAsPhone(path: string): Promise<{ status?: number; type?: string; body: string }> {
  return new Promise((done, fail) => {
    const headers = { Host: PHONE.host, "Tailscale-User-Login": PHONE.login };
    const asking = request({ host: "127.0.0.1", port: app.phonePort, path, headers, agent: false }, async (answer) => {
      let body = "";
      for await (const part of answer) body += part;
      done({ status: answer.statusCode, type: answer.headers["content-type"], body });
    });
    asking.once("error", fail).end();
  });
}

/** When a job last ended, as the engine read it from the database. */
const readLastJob = (page: Page): Promise<string> =>
  page.evaluate(async () => (await (await window.callApi("/api/health")).json()).last_job_at);

test.afterEach(() => app.stop());

test.describe("the open window", () => {
  let page: Page;

  test.beforeEach(async () => {
    app = await startApp();
    page = await app.findPage();
  });

  test("shows the first page and Settings with what the engine says, also after they were loaded again", async () => {
    // The drawing is a file of its own, which the security policy has to let in.
    const measureDrawing = () => page.locator(".step-drawing use").evaluate((it: SVGUseElement) => it.getBBox().width);
    for (let count = 0; count < 2; count++) {
      await expect(page.getByRole("heading", { level: 1 })).toHaveText("Connect Canvas");
      await expect.poll(measureDrawing).toBeGreaterThan(400);
      await page.reload();
    }
    expect(page.url()).toBe(FIRST_SCREEN);
    await openSettings(page);
    for (let count = 0; count < 2; count++) {
      await expect(page.getByRole("heading", { level: 1 })).toHaveText("Settings");
      await expect(page.getByText(/^Version \d+\.\d+\.\d+$/)).toBeVisible();
      await expect(page.getByRole("button", { name: "Turn on", exact: true })).toBeVisible();
      await page.reload();
    }
    expect(await readLastJob(page)).toMatch(/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/);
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
        size_bytes: 256,
        bytes: Array.from({ length: 256 }, (_, index) => index),
      },
    });
  });

  test("goes on when Tauri has to use its second way in", async () => {
    const answers = await page.evaluate(async () => {
      const upload = async () => {
        const body = Uint8Array.from([0, 127, 128, 255]);
        const answer = await window.callApi("/api/test/upload", { method: "POST", body });
        return { status: answer.status, bytes: (await answer.json()).bytes };
      };
      const realFetch = window.fetch;
      window.fetch = () => Promise.reject(new TypeError("on purpose"));
      const during = await upload();
      window.fetch = realFetch;
      return [during, await upload()];
    });
    const expected = { status: 200, bytes: [0, 127, 128, 255] };
    expect(answers).toEqual([expected, expected]);
  });

  test("runs a change only once when its answer got lost and Tauri sends it again", async () => {
    const answer = await page.evaluate(async () => {
      const realFetch = window.fetch;
      window.fetch = async (...call) => {
        await realFetch(...call);
        throw new TypeError("on purpose");
      };
      const answer = await window.callApi("/api/test/change", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ sync_minutes: 30 }),
      });
      window.fetch = realFetch;
      return { status: answer.status, body: await answer.json() };
    });
    expect(answer).toEqual({
      status: 409,
      body: { error: { code: "conflict", message: "This may already have worked. Look before you try again." } },
    });
    expect(app.readLog().match(/"route":"\/api\/test\/change"/g)).toHaveLength(1);
  });

  test("refuses a change without an id, and remembers only the last ones", async () => {
    const statuses = await page.evaluate(async () => {
      const internals = (window as unknown as Internals).__TAURI_INTERNALS__;
      const change = async (id?: string) => {
        const headers: Record<string, string> = { "X-Method": "POST", "X-Path": "/api/test/upload" };
        if (id !== undefined) headers["X-Request-Id"] = id;
        const bytes = await internals.invoke<ArrayBuffer>("api", new Uint8Array(), { headers });
        return /"status":(\d+)/.exec(new TextDecoder().decode(bytes.slice(4)))?.[1];
      };
      const first = crypto.randomUUID();
      const statuses = [await change(), await change(""), await change("a".repeat(500))];
      statuses.push(await change(first), await change(first));
      for (let count = 0; count < 256; count++) await change(crypto.randomUUID());
      statuses.push(await change(first));
      return statuses;
    });
    expect(statuses).toEqual(["400", "400", "400", "200", "409", "200"]);
  });

  test("lets the phone in only while it is on, after the student allowed it", async () => {
    const change = (path: string, body: object) =>
      page.evaluate(
        async ([path, body]) => {
          const headers = { "Content-Type": "application/json" };
          return (await window.callApi(path, { method: "POST", headers, body })).status;
        },
        [path, JSON.stringify(body)] as const,
      );
    await expect(askAsPhone("/")).rejects.toThrow("ECONNREFUSED");

    expect(await change("/api/settings/phone", { is_on: true })).toBe(200);
    expect((await askAsPhone("/")).status).toBe(403);
    expect(await change("/api/settings/phone/allow", PHONE)).toBe(200);

    const start = await askAsPhone("/");
    expect(start).toMatchObject({ status: 200, type: "text/html" });
    const script = /src="(\/assets\/[^"]+\.js)"/.exec(start.body)?.[1] ?? "no script";
    expect(await askAsPhone(script)).toMatchObject({ status: 200, type: "text/javascript" });
    expect(await askAsPhone("/settings")).toMatchObject({ status: 200, type: "text/html" });
    expect((await askAsPhone("/assets/gone.js")).status).toBe(404);
    expect((await askAsPhone("/api/me")).body).toBe('{"caller":"phone"}');

    expect(await change("/api/settings/phone", { is_on: false })).toBe(200);
    await expect(askAsPhone("/")).rejects.toThrow("ECONNREFUSED");
  });

  test("never lets a development build start with Windows", async () => {
    await openSettings(page);
    await expect(page.getByText("Start with Windows")).toBeVisible();
    await page.getByRole("button", { name: "Turn on starting with Windows" }).click();
    await expect(page.getByRole("alert")).toContainText("Only the installed app can start with Windows");
    expect(readStartEntries()).not.toMatch(/study-app|Project COM/);
  });

  test("still answers after a request panicked", async () => {
    const read = (path: string) =>
      page.evaluate(async (path) => {
        const answer = await window.callApi(path);
        return { status: answer.status, body: await answer.json() };
      }, path);
    const panicked = await read("/api/test/panic");
    expect(panicked).toMatchObject({ status: 500, body: { error: { code: "internal" } } });
    expect(app.readLog()).toContain('"cause":"on purpose"');
    const next = await read("/api/health");
    expect(next).toMatchObject({ status: 200, body: { last_job_at: expect.any(String) } });
  });

  test("refuses an address that doesn't begin with /api/", async () => {
    for (const path of ["/index.html", "api/health", "/apis", "https://example.com/api/health"]) {
      const answer = await page.evaluate(async (path) => {
        // Straight to the command, since callApi is not what protects it.
        const internals = (window as unknown as Internals).__TAURI_INTERNALS__;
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

    expect(page.url()).toBe(FIRST_SCREEN);
    expect(page.context().pages()).toHaveLength(1);
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  });
});

test("the app goes on without its window, and a second start opens it again", async () => {
  app = await startApp();
  await app.findPage();

  const closed_at = Date.now();
  expect(app.closeWindow()).toEqual([TITLE]);
  await expect.poll(app.findWindows).toEqual([]);
  await new Promise((done) => setTimeout(done, 62_000)); // the test job runs once a minute
  expect(app.isRunning()).toBe(true);
  expect(app.findWindows()).toEqual([]);

  const opened_at = Date.now();
  await app.startAgain();
  await expect.poll(app.findWindows).toEqual([TITLE]);
  const last_job_at = Date.parse(await readLastJob(await app.findPage()));
  expect(last_job_at).toBeGreaterThan(closed_at);
  expect(last_job_at).toBeLessThan(opened_at);
});

test("a second start while the first one is still starting leaves one app with one window", async () => {
  app = await startApp();
  await app.startAgain();
  expect(app.isRunning()).toBe(true);
  await expect.poll(app.findWindows).toEqual([TITLE]);
});

test("started with --hidden there is no window, and the tray's Open and Quit do what they say", async () => {
  app = await startApp("--hidden");
  await new Promise((done) => setTimeout(done, 4_000));
  expect(app.isRunning()).toBe(true);
  expect(app.findWindows()).toEqual([]);

  // Nobody can click the tray in a test, so a second start hands the same names to the tray's handler.
  await app.startAgain("--test-tray=open");
  await expect((await app.findPage()).getByRole("heading", { level: 1 })).toBeVisible();
  expect(app.closeWindow()).toEqual([TITLE]);
  await expect.poll(app.findWindows).toEqual([]);

  // Without a connection "Sync now" opens the page that makes one.
  await app.startAgain("--test-tray=sync");
  await expect((await app.findPage()).getByRole("heading", { level: 1 })).toHaveText("Connect Canvas");

  await app.startAgain("--test-tray=quit");
  await expect.poll(app.isRunning, { timeout: 10_000 }).toBe(false);
});

test("a restore restarts the app, which opens its window again although it was started with --hidden", async () => {
  app = await startApp("--hidden");
  await app.startAgain();
  let page = await app.findPage();
  await openSettings(page);
  const turnOn = () => page.getByRole("button", { name: "Turn on", exact: true });
  const list = async (): Promise<unknown[]> => page.evaluate(async () => (await window.callApi("/api/backups")).json());
  await expect.poll(async () => (await list()).length).toBe(1); // the first one is made by itself
  await turnOn().click();
  await expect(turnOn()).toHaveCount(0);

  await page.getByRole("button", { name: "Choose a backup" }).click();
  await page.getByRole("button", { name: "Restore this backup" }).click();
  await expect.poll(() => app.isRunning(), { timeout: 20_000 }).toBe(false);
  try {
    page = await app.findPage();
    await openSettings(page);
    await expect(turnOn()).toBeVisible();
    await expect(page.getByText(/^Last restored /)).toBeVisible();
    expect(await list()).toHaveLength(2); // the safety backup too
  } finally {
    await app.quitRestarted();
  }
});

test("an app that can't start says why in a message box, and ends with it", async () => {
  const home = makeHome();
  writeFileSync(join(home, "data"), "a file where the folder should be");
  app = await startAppIn(home, {});
  await expect.poll(app.findWindows, { timeout: 20_000 }).toEqual([TITLE]);

  // The box is still the only window after a second start.
  await app.startAgain();
  await new Promise((done) => setTimeout(done, 2_000));
  expect(app.findWindows()).toEqual([TITLE]);
  expect(readFileSync(join(home, "logs", "startup-error.log"), "utf8")).not.toBe("");

  app.closeWindow(); // the X of a box that only has an OK means OK
  await expect.poll(app.isRunning, { timeout: 10_000 }).toBe(false);
});

test("an app whose window can't be built says why in one message box, and ends with it", async () => {
  const home = makeHome();
  app = await startAppIn(home, { WEBVIEW2_BROWSER_EXECUTABLE_FOLDER: join(home, "no-browser-here") });
  const waitForFailures = (count: number) =>
    expect(() => expect(app.readLog().match(/the window did not open/g)).toHaveLength(count)).toPass({
      timeout: 45_000,
    });
  await waitForFailures(1);
  await app.startAgain();
  await waitForFailures(2);
  await expect.poll(app.findWindows).toEqual([TITLE]);

  app.closeWindow();
  await expect.poll(app.isRunning, { timeout: 10_000 }).toBe(false);
});

test("a later window that can't be built is told too, and the app goes on", async () => {
  const home = makeHome();
  // A link to the installed browser, so that it can go missing while the app runs.
  const browserLink = join(home, "browser");
  const linkBrowser = () => symlinkSync(findInstalledBrowser(), browserLink, "junction");
  linkBrowser();
  app = await startAppIn(home, { WEBVIEW2_BROWSER_EXECUTABLE_FOLDER: browserLink });
  await app.findPage();
  app.closeWindow();
  await expect.poll(app.findWindows).toEqual([]);
  unlinkSync(browserLink); // only the link

  await app.startAgain();
  // The log first: the window itself, with the same title, is there for a moment before its page fails.
  await expect.poll(app.readLog, { timeout: 20_000 }).toContain("the window did not open");
  await expect.poll(app.findWindows).toEqual([TITLE]);
  app.closeWindow();
  await expect.poll(app.findWindows).toEqual([]);
  expect(app.isRunning()).toBe(true);

  linkBrowser();
  await app.startAgain();
  await expect((await app.findPage()).getByRole("heading", { level: 1 })).toBeVisible();
});

/** WebView2 is part of Windows 11 and keeps each version in a folder of its own. */
/** What Windows starts after signing in. Only read. */
const readStartEntries = () =>
  execFileSync("reg.exe", ["query", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run"], { encoding: "utf8" });

function findInstalledBrowser() {
  const folder = "C:/Program Files (x86)/Microsoft/EdgeWebView/Application";
  const versions = readdirSync(folder).filter((name) => /^\d+(\.\d+){3}$/.test(name));
  const version = versions.sort((a, b) => a.localeCompare(b, "en", { numeric: true })).at(-1);
  if (!version) throw new Error(`no WebView2 in ${folder}`);
  return join(folder, version);
}
