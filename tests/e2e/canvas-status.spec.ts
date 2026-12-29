import { expect, type Page, test } from "@playwright/test";
import { startTestApp, type TestApp } from "./start-test-app.ts";

const LONG_HOST = "canvas.the-very-long-name-of-a-made-up-university-in-the-mountains.example";
const ADDRESS = {
  origin: `https://${LONG_HOST}`,
  host: LONG_HOST,
  token_page: `https://${LONG_HOST}/profile/settings`,
};
const WORKING = {
  address: ADDRESS,
  needs_address: false,
  expires_on: "2026-11-05",
  state: "working",
  words: "Synced 12 min ago",
  age: "Synced 12 min ago",
  is_problem: false,
  needs_token: false,
  is_syncing: false,
};
const EXPIRED = {
  state: "expired",
  words: "Canvas login expired. Showing data from Tue 4:10.",
  is_problem: true,
  needs_token: true,
};
const OFFLINE = {
  state: "offline",
  words: "Canvas can't be reached. The app tries again by itself. Showing data from Tue 4:10.",
  is_problem: true,
};
let app: TestApp;

test.use({ timezoneId: "America/Chicago" });
test.afterEach(() => app.stop());

/** What the app hears about the connection. `change` counts from the next time that it asks. */
async function open(page: Page, caller: "window" | "phone", first: object) {
  app = await startTestApp(caller);
  let connection = { ...WORKING, ...first };
  await page.route("**/api/canvas", (route) =>
    route.fulfill({ json: { connection, first_expiry: "2026-10-07", usual_expiry: "2026-11-05" } }),
  );
  await page.goto(`${app.address}/courses`);
  return (change: object) => {
    connection = { ...connection, ...change };
  };
}

const problem = (page: Page) => page.locator("main [aria-live=polite] .problem");
const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const canvasSection = (page: Page) => page.getByRole("region", { name: "Canvas" });

test("while all is well only the navigation says when the last sync was, and leads to Settings", async ({ page }) => {
  await open(page, "window", {});
  const line = page.getByRole("navigation", { name: "Main" }).getByRole("link", { name: "Synced 12 min ago" });
  await expect(line).toBeVisible();
  await expect(problem(page)).toHaveCount(0);
  await line.click();
  await expect(canvasSection(page)).toContainText("Synced 12 min ago");
  await expect(canvasSection(page)).toContainText(
    "The app reminds you 7, 3 and 1 days before that, only here in the app.",
  );
  await page.setViewportSize({ width: 390, height: 800 });
  await expect(line).toBeHidden();
  await expect(canvasSection(page)).toContainText("Synced 12 min ago");
});

test("an expired login is told on every screen, and its button opens the place for a new token", async ({ page }) => {
  await open(page, "window", EXPIRED);
  await expect(problem(page)).toContainText(EXPIRED.words);
  await expect(page.getByRole("navigation", { name: "Main" })).not.toContainText("Synced");
  await expect(problem(page).getByRole("link", { name: "Get a new token in Canvas" })).toHaveAttribute(
    "href",
    ADDRESS.token_page,
  );
  await problem(page).getByRole("link", { name: "Replace token" }).click();
  await expect(page).toHaveURL(`${app.address}/settings`);
  await expect(page.getByLabel("Token", { exact: true })).toBeFocused();
  await button(page, "Cancel").click();
  await expect(page.getByLabel("Token", { exact: true })).toHaveCount(0);
  // From Settings itself it opens once more.
  await problem(page).getByRole("link", { name: "Replace token" }).click();
  await expect(page.getByLabel("Token", { exact: true })).toBeFocused();
});

test("an address that nothing confirms is not linked", async ({ page }) => {
  await open(page, "window", { ...EXPIRED, needs_address: true, expires_on: null });
  await expect(problem(page)).toContainText(EXPIRED.words);
  await expect(problem(page).getByRole("link")).toHaveText(["Replace token"]);
  expect(await page.locator("main").innerHTML()).not.toContain(LONG_HOST);
});

test("the phone gets the words, and the way to the PC in place of the button", async ({ page }) => {
  await open(page, "phone", EXPIRED);
  await expect(problem(page)).toContainText(`${EXPIRED.words} Replace it in the app on your PC.`);
  await expect(problem(page).getByRole("link", { name: "Replace token" })).toHaveCount(0);
  await expect(problem(page).getByRole("button")).toHaveCount(0);
  await expect(problem(page).getByRole("link", { name: "Get a new token in Canvas" })).toBeVisible();
});

test("what a new token doesn't help can be tried again", async ({ page }) => {
  const change = await open(page, "phone", OFFLINE);
  await expect(problem(page)).toContainText(OFFLINE.words);
  await expect(problem(page).getByRole("link")).toHaveCount(0);
  await page.route("**/api/canvas/sync", (route) => {
    change({ is_syncing: true });
    return route.fulfill({ status: 200 });
  });
  await problem(page).getByRole("button", { name: "Sync now" }).click();
  await expect(problem(page).getByRole("button")).toHaveText("Syncing...");
  await expect(problem(page).getByRole("button")).toHaveAttribute("aria-disabled", "true");
  // The end comes to the page by itself, and everything on it is read again.
  const read = page.waitForRequest("**/api/courses");
  change({ ...WORKING });
  await read;
  await expect(problem(page)).toHaveCount(0);
  await expect(page.locator("main")).toBeFocused(); // the button is gone
});

test("in Settings the problem and its button stand only once", async ({ page }) => {
  const change = await open(page, "window", OFFLINE);
  await page.getByRole("link", { name: "Settings" }).click();
  const canvas = canvasSection(page);
  await expect(canvas).toContainText("Synced 12 min ago");
  await expect(page.getByText(OFFLINE.words)).toHaveCount(1);
  await expect(button(page, "Sync now")).toHaveCount(1);
  // The bar has another button now, so this one is the only way to sync.
  change({ ...WORKING, ...EXPIRED });
  await page.reload();
  await expect(page.getByText(EXPIRED.words)).toHaveCount(1);
  await expect(canvas.getByRole("button", { name: "Sync now" })).toBeVisible();
  // What has expired doesn't expire on a day to come.
  await expect(canvas).toContainText(`For ${LONG_HOST}`);
  await expect(canvas).not.toContainText("The token expires on");
  await expect(canvas).not.toContainText("reminds you");
});

test("a last day that is over is not told as one to come", async ({ page }) => {
  await open(page, "window", { ...OFFLINE, expires_on: "2026-10-05" });
  await page.getByRole("link", { name: "Settings" }).click();
  await expect(canvasSection(page)).toContainText(`Connected to ${LONG_HOST}`);
  await expect(canvasSection(page)).not.toContainText("The token expires on");
});

test("on a small phone a button goes below long words, and the icon stays at their first line", async ({ page }) => {
  await open(page, "window", {});
  await page.route("**/api/health", async (route) => {
    const health = await (await route.fetch()).json();
    const backups = [{ is_second: false, last_good_at: "2026-10-01T20:30:00Z", is_late: true }];
    await route.fulfill({ json: { ...health, backups } });
  });
  await page.goto(`${app.address}/settings`);
  await page.setViewportSize({ width: 320, height: 800 });
  const box = async (it: ReturnType<Page["locator"]>) =>
    (await it.boundingBox()) ?? { x: 0, y: 0, width: 0, height: 0 };
  const login = canvasSection(page).getByRole("listitem").filter({ hasText: "Login" });
  const words = await box(login.locator("div").first());
  expect((await box(login.getByRole("button"))).y).toBeGreaterThanOrEqual(words.y + words.height);
  const urgent = page.locator(".rows small.urgent");
  await urgent.locator("span").evaluate((it) => it.append(" and these made-up words need a second line, and a third"));
  const [all, icon] = [await box(urgent), await box(urgent.locator(".icon"))];
  expect(all.height).toBeGreaterThan(30);
  expect(icon.y - all.y).toBeLessThan(6);
});

test("Sync now that is refused says why", async ({ page }) => {
  await open(page, "window", {});
  await page.getByRole("link", { name: "Settings" }).click();
  await page.route("**/api/canvas/sync", (route) =>
    route.fulfill({ status: 500, json: { error: { code: "internal", message: "Made up: it can't start." } } }),
  );
  await button(page, "Sync now").click();
  await expect(canvasSection(page).getByRole("alert")).toHaveText("Made up: it can't start.");
});

test("Sync now reads Canvas again, and the page shows it by itself", async ({ page }) => {
  app = await startTestApp("window");
  const data = { address: await app.findCanvas(), token: "made-up-token-of-sam", expires_on: "2026-11-04" };
  expect((await page.request.post(`${app.address}/api/canvas/connect`, { data })).ok()).toBe(true);
  await page.goto(app.address);
  const nav = page.getByRole("navigation", { name: "Main" });
  await expect(nav).toContainText("Synced just now");
  await page.getByRole("button", { name: "Save courses" }).click();
  await app.moveClock("2026-10-06T14:10:00Z");
  await page.reload();
  await expect(nav).toContainText("Synced just now");
  await app.moveClock("2026-10-06T14:20:00Z");
  await page.reload();
  await expect(nav).toContainText("Synced 10 min ago");
  await page.getByRole("link", { name: "Settings" }).click();
  await button(page, "Sync now").click();
  await expect(canvasSection(page)).toContainText("Synced just now");
  await expect(button(page, "Sync now")).toBeVisible();
});

test("nothing is wider than the page, in any state and at any width", async ({ page }) => {
  const change = await open(page, "window", EXPIRED);
  for (const state of [EXPIRED, OFFLINE, WORKING]) {
    change({ ...WORKING, ...state });
    for (const path of ["courses", "settings"]) {
      await page.goto(`${app.address}/${path}`);
      await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
      for (const width of [1376, 1280, 1100, 1000, 720, 390, 320]) {
        await page.setViewportSize({ width, height: 800 });
        const main = page.locator("main");
        expect(await main.evaluate((it) => it.scrollWidth - it.clientWidth), `${path}, ${width} px`).toBe(0);
      }
    }
  }
});
