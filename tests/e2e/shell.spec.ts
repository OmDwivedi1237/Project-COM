import { expect, type Page, test } from "@playwright/test";
import type { Health } from "../../src/web/api-types/Health.ts";
import type { Settings } from "../../src/web/api-types/Settings.ts";
import { startTestApp, type TestApp } from "./start-test-app.ts";

const HEALTHY: Health = {
  version: "0.1.0",
  last_job_at: null,
  job_problems: [],
  phone_problem: null,
  start_problem: null,
  backups: [],
};
let app: TestApp;

test.afterEach(() => app.stop());

async function open(page: Page, caller: "window" | "phone", path = "/settings") {
  app = await startTestApp(caller);
  await page.goto(app.address + path);
}

const problemsOf = (page: Page) => page.locator("main [aria-live=polite] .problem");

for (const caller of ["window", "phone"] as const) {
  for (const width of [390, 1280]) {
    test(`Settings opens with the keyboard only, as the ${caller}, ${width} px wide`, async ({ page }) => {
      await page.setViewportSize({ width, height: 600 });
      await open(page, caller, "/");
      await expect(page).toHaveTitle("Connect Canvas - Project COM");

      await page.keyboard.press("Tab");
      await expect(page.getByRole("link", { name: "Skip to content" })).toBeFocused();
      await expect(page.getByRole("link", { name: "Skip to content" })).toBeInViewport();
      const nav = page.getByRole("navigation", { name: "Main" });
      await page.keyboard.press("Tab");
      await expect(nav.getByRole("link", { name: "Courses" })).toBeFocused();
      await expect(nav.getByRole("link", { name: "Courses" })).toHaveAttribute("aria-current", "page");
      await page.keyboard.press("Tab");
      const link = nav.getByRole("link", { name: "Settings" });
      await expect(link).toBeFocused();
      await expect(link).toHaveCSS("outline-width", "2px");
      await page.keyboard.press("Enter");

      await expect(page).toHaveURL(`${app.address}/settings`);
      await expect(link).toHaveAttribute("aria-current", "page");
      await expect(page.getByRole("heading", { level: 1 })).toHaveText("Settings");
      await expect(page.getByText("Version 0.1.0")).toBeVisible();

      const isWindow = caller === "window";
      await expect(page.getByRole("heading", { name: "Phone", exact: true })).toHaveCount(isWindow ? 1 : 0);
      await expect(page.getByRole("heading", { name: "Backups", exact: true })).toHaveCount(isWindow ? 1 : 0);
      await expect(page.getByRole("button")).toHaveCount(isWindow ? 8 : 0);
      await expect(page.locator(".titlebar")).toHaveCount(isWindow ? 1 : 0);
      await expect(page.locator(".window-buttons")).toHaveCount(0); // a browser has its own
      await expect(page.locator("main")).toBeInViewport({ ratio: 0.9 });
    });
  }
}

test("skipping to the content leaves the navigation behind", async ({ page }) => {
  await open(page, "window");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(page.locator("main")).toBeFocused();
  const first = page.getByRole("button", { name: "Turn off starting with Windows" });
  await expect(first).toBeVisible(); // Tab goes past what isn't loaded yet
  await page.keyboard.press("Tab");
  await expect(first).toBeFocused();
});

test("with no problem the status line is there and empty", async ({ page }) => {
  await open(page, "window");
  await expect(page.getByText("Version 0.1.0")).toBeVisible();
  await expect(page.locator("main > :first-child")).toHaveAttribute("aria-live", "polite");
  await expect(problemsOf(page)).toHaveCount(0);
});

test("the status line tells each problem in words, the most serious first", async ({ page }) => {
  app = await startTestApp("window");
  const job_problems = [{ name: "backup", message: "The backup didn't work. The made-up folder is full." }];
  let health: Health = { ...HEALTHY, job_problems, phone_problem: "Made up: port 1 is not free." };
  health.start_problem = "Made up: the backup couldn't be opened.";
  let isAnswering = true;
  await page.route("**/api/health", (route) => (isAnswering ? route.fulfill({ json: health }) : route.abort()));
  await page.goto(`${app.address}/settings`);

  const problems = problemsOf(page);
  await expect(problems).toHaveCount(3);
  await expect(problems.nth(0)).toHaveText("Made up: the backup couldn't be opened.");
  await expect(problems.nth(1)).toHaveText("The backup didn't work. The made-up folder is full.");
  await expect(problems.nth(2)).toContainText("Made up: port 1 is not free.");

  isAnswering = false;
  await page.clock.install({ time: "2026-10-06T12:00:00Z" });
  await page.reload();
  await expect(problems).toHaveCount(1);
  await expect(problems.first()).toContainText("isn't answering");
  await expect(problems.first().locator("time")).toHaveCount(0); // nothing was ever read

  isAnswering = true;
  await problems.getByRole("button", { name: "Try again" }).click();
  await expect(problems).toHaveCount(3);

  // What was read stays on the screen, with its age.
  isAnswering = false;
  await page.clock.runFor(61_000);
  await expect(problems).toHaveCount(4);
  await expect(problems.first()).toContainText("isn't answering");
  await expect(problems.first().locator("time")).toHaveAttribute("datetime", /^2026-10-06T12:0/);
  await expect(page.getByText("Version 0.1.0")).toBeVisible();

  isAnswering = true;
  health = HEALTHY;
  await problems.getByRole("button", { name: "Try again" }).click();
  await expect(problems).toHaveCount(0);
  await expect(page.locator("main")).toBeFocused(); // the button is gone
});

test("an engine that never answers is told too", async ({ page }) => {
  app = await startTestApp("window");
  await page.clock.install();
  await page.route("**/api/health", () => {}); // left open
  await page.goto(`${app.address}/settings`);
  await expect(page.getByRole("button", { name: "Turn on" })).toBeVisible();
  await page.clock.runFor(16_000);
  await expect(problemsOf(page)).toContainText("isn't answering");
});

test("a screen reads its data again every 60 seconds and when it is shown again", async ({ page }) => {
  app = await startTestApp("window");
  await page.clock.install();
  let count = 0;
  await page.route("**/api/settings", (route) => {
    count++;
    return route.continue();
  });
  await page.goto(`${app.address}/settings`);
  await expect(page.getByRole("button", { name: "Turn on" })).toBeVisible();
  expect(count).toBe(1);
  await page.clock.runFor(59_000);
  expect(count).toBe(1);
  await page.clock.runFor(1_500);
  await expect.poll(() => count).toBe(2);
  await page.evaluate(() => document.dispatchEvent(new Event("visibilitychange")));
  await expect.poll(() => count).toBe(3);

  // While nobody sees it, it reads nothing.
  await page.evaluate(() => Object.defineProperty(document, "hidden", { value: true, configurable: true }));
  await page.clock.runFor(180_000);
  await page.evaluate(() => Object.defineProperty(document, "hidden", { value: false }));
  await page.evaluate(() => document.dispatchEvent(new Event("visibilitychange")));
  await expect.poll(() => count).toBe(4);
});

test("an answer that isn't JSON is told in words", async ({ page }) => {
  app = await startTestApp("phone");
  await page.route("**/api/health", (route) => route.fulfill({ contentType: "text/html", body: "<p>Made up</p>" }));
  await page.goto(`${app.address}/settings`);
  await expect(problemsOf(page)).toContainText("Your PC isn't answering.");
});

test("a screen that breaks says so and can be loaded again", async ({ page }) => {
  app = await startTestApp("window");
  await page.route("**/api/settings", (route) => route.fulfill({ json: { phone: { is_on: true } } }));
  await page.goto(`${app.address}/settings`);
  await expect(page.getByRole("alert")).toContainText("This screen stopped working.");
  await expect(page.locator("main")).toBeInViewport({ ratio: 0.9 });
  expect((await page.locator("main").boundingBox())?.width).toBe(page.viewportSize()?.width);

  await page.unroute("**/api/settings");
  await page.getByRole("button", { name: "Load again" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Settings");
});

test("a narrow title bar keeps its color, so that no row shows through", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 600 });
  await open(page, "window");
  const readColor = (part: string) =>
    page.locator(part).evaluate((element) => getComputedStyle(element).backgroundColor);
  expect(await readColor(".titlebar")).toBe(await readColor(".nav"));
});

test("a phone held sideways has large buttons, and nothing under its camera", async ({ browser }) => {
  app = await startTestApp("window"); // it has a button
  const context = await browser.newContext({ viewport: { width: 844, height: 390 }, hasTouch: true, isMobile: true });
  const page = await context.newPage();
  const devtools = await context.newCDPSession(page);
  await devtools.send("Emulation.setSafeAreaInsetsOverride", { insets: { left: 47, right: 47 } });
  await page.goto(`${app.address}/settings`);
  const button = await page.getByRole("button", { name: "Turn on" }).boundingBox();
  const link = await page.getByRole("link", { name: "Settings" }).boundingBox();
  const main = await page.locator("main").boundingBox();
  expect(button?.height).toBeGreaterThanOrEqual(44);
  expect(link?.height).toBeGreaterThanOrEqual(44);
  expect(link?.x).toBeGreaterThanOrEqual(47);
  expect((main?.x ?? 0) + (main?.width ?? 0)).toBe(844 - 47);
  await context.close();
});

test("an outside link in the window is opened by the app, and a failure is told", async ({ page }) => {
  await open(page, "window");
  const opened = page.waitForRequest("**/api/open");
  const link = page.getByRole("link", { name: /Tailscale/ });
  await link.click();
  expect((await opened).postDataJSON()).toEqual({ url: await link.getAttribute("href") });
  expect(page.url()).toBe(`${app.address}/settings`);
  expect(page.context().pages()).toHaveLength(1);

  await page.route("**/api/open", (route) =>
    route.fulfill({ status: 500, json: { error: { code: "internal", message: "Made up: no browser." } } }),
  );
  await link.click();
  await expect(page.getByRole("alert")).toHaveText("Made up: no browser.");
  await expect(page.getByRole("alert").locator("svg")).toBeVisible();
});

test("an outside link on the phone is a plain link", async ({ page }) => {
  app = await startTestApp("phone");
  // No screen of the phone has one yet, so it is shown the part of the window.
  const settings: Settings = { pc: null, phone: { is_on: true, approved: null, waiting: [] }, backup: null };
  await page.route("**/api/settings", (route) => route.fulfill({ json: settings }));
  await page.goto(`${app.address}/settings`);
  const link = page.getByRole("link", { name: /Tailscale/ });
  await expect(link).toHaveAttribute("rel", "noopener noreferrer");
  // Not followed, so that no test goes to a real website: the browser would, because nothing stops the click.
  const isStopped = await link.evaluate(
    (link) =>
      new Promise((done) => {
        window.addEventListener("click", (event) => {
          done(event.defaultPrevented);
          event.preventDefault();
        });
        (link as HTMLElement).click();
      }),
  );
  expect(isStopped).toBe(false);
});
