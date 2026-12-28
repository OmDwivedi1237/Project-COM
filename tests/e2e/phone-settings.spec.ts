import { expect, type Page, test } from "@playwright/test";
import type { Settings } from "../../src/web/api-types/Settings.ts";
import { startTestApp, type TestApp } from "./start-test-app.ts";

const LOGIN = "sam@example.com";
const HOST = "made-up-pc.tail0000.ts.net";
let app: TestApp;

test.beforeEach(async ({ page }) => {
  app = await startTestApp("window");
  await page.goto(`${app.address}/settings`);
});

test.afterEach(() => app.stop());

const phone = (page: Page) => page.getByRole("region", { name: "Phone" });
const press = (page: Page, name: string) => phone(page).getByRole("button", { name, exact: true }).click();
/** The screen looks again when it is shown again. */
const showAgain = (page: Page) => page.evaluate(() => document.dispatchEvent(new Event("visibilitychange")));

test("a phone is let in, taken back, and refused in Settings", async ({ page }) => {
  await press(page, "Turn on");
  await expect(phone(page).getByRole("button", { name: "Turn off" })).toBeFocused();
  await expect(phone(page).getByRole("status")).toHaveText("Phone access is on.");
  await expect(phone(page)).toContainText("No phone has asked yet");

  expect(await app.knock(LOGIN, HOST)).toBe(403);
  await showAgain(page);
  await expect(phone(page)).toContainText(`${LOGIN} wants access`);
  await expect(phone(page)).toContainText(HOST);
  await press(page, `Allow ${LOGIN}`);
  await expect(phone(page)).toContainText("Allowed");
  await expect(phone(page).getByRole("heading")).toBeFocused(); // the button is gone
  expect(await app.knock(LOGIN, HOST)).toBe(200);

  // A second one replaces the first, and that is said before it is pressed.
  expect(await app.knock("alex@example.com", HOST)).toBe(403);
  await showAgain(page);
  await expect(phone(page)).toContainText(`${LOGIN} loses access`);
  await press(page, "Refuse alex@example.com");
  await expect(phone(page)).not.toContainText("alex@example.com wants");

  // The same login at another address of this PC replaces nobody.
  expect(await app.knock(LOGIN, "another-name.tail0000.ts.net")).toBe(403);
  await showAgain(page);
  await expect(phone(page)).toContainText(`${LOGIN} wants access`);
  await expect(phone(page)).not.toContainText("loses access");

  await press(page, `Remove access for ${LOGIN}`);
  await expect(phone(page).getByRole("status")).toHaveText(`${LOGIN} has no access.`);
  await expect(phone(page)).not.toContainText("Allowed");
  expect(await app.knock(LOGIN, HOST)).toBe(403);

  await press(page, "Turn off");
  await expect(phone(page).getByRole("button", { name: "Turn on" })).toBeVisible();
});

test("Settings says who gets in, in plain words", async ({ page }) => {
  await expect(phone(page)).toContainText("Any device that is signed in to Tailscale with the login you allow gets in");
  await expect(phone(page)).toContainText("If you lose your phone, remove it");
  await expect(phone(page)).toContainText("Allowing a second login replaces the first");
  await expect(phone(page)).toContainText("another program on this PC could pretend to be your phone");
});

test("a change that fails says why, and one that runs can't be pressed twice", async ({ page }) => {
  let calls = 0;
  let answer = () => {};
  const isAnswered = new Promise<void>((done) => {
    answer = done;
  });
  await page.route("**/api/settings/phone", async (route) => {
    calls++;
    await isAnswered;
    await route.fulfill({ status: 500, json: { error: { code: "internal", message: "Made up: it is full." } } });
  });
  const button = phone(page).getByRole("button");
  await button.click();
  await expect(button).toHaveText("Saving...");
  await expect(button).toHaveAttribute("aria-disabled", "true");
  await button.click({ force: true }); // Playwright itself would wait
  answer();
  await expect(phone(page).getByRole("alert")).toHaveText("Made up: it is full.");
  await expect(button).toHaveText("Turn on");
  expect(calls).toBe(1);
});

test("nothing scrolls sideways at any width, also with the longest login and address", async ({ page }) => {
  const long = { login: `${"a".repeat(242)}@example.com`, host: `${`${"b".repeat(60)}.`.repeat(4)}ts.net` };
  const settings: Settings = {
    pc: null,
    phone: { is_on: true, approved: long, waiting: [long, { login: LOGIN, host: HOST }] },
    backup: null,
  };
  await page.route("**/api/settings", (route) => route.fulfill({ json: settings }));
  await page.reload();
  await expect(phone(page)).toContainText("Allowed");
  for (const width of [1376, 1280, 1100, 1000, 720, 390, 320]) {
    await page.setViewportSize({ width, height: 600 });
    const sideways = await page.evaluate(() =>
      [document.documentElement, document.querySelector("main")].map((part) =>
        part ? part.scrollWidth - part.clientWidth : -1,
      ),
    );
    expect(sideways, `${width} px`).toEqual([0, 0]);
    // Every button is as large as DESIGN.md asks for, and inside the page.
    for (const button of await page.getByRole("button").all()) {
      const box = await button.boundingBox();
      expect(box?.height, `${width} px`).toBeGreaterThanOrEqual(width <= 704 ? 44 : 34);
      expect((box?.x ?? width) + (box?.width ?? 0), `${width} px`).toBeLessThanOrEqual(width);
    }
  }
});

test("a login is drawn as text, never as HTML", async ({ page }) => {
  const login = "<b>sam</b>@example.com";
  const settings: Settings = {
    pc: null,
    phone: { is_on: true, approved: null, waiting: [{ login, host: HOST }] },
    backup: null,
  };
  await page.route("**/api/settings", (route) => route.fulfill({ json: settings }));
  await page.reload();
  await expect(phone(page)).toContainText(`${login} wants access`);
});

test("on a narrow screen the buttons go below a login instead of squeezing it", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 600 });
  await press(page, "Turn on");
  expect(await app.knock("maximiliana.featherstonehaugh@students.example.com", HOST)).toBe(403);
  await showAgain(page);
  const row = phone(page).getByRole("listitem").filter({ hasText: "wants access" });
  const words = await row.locator("b").boundingBox();
  const button = await row.getByRole("button", { name: "Allow" }).boundingBox();
  expect(words?.width).toBeGreaterThan(250);
  expect(button?.y).toBeGreaterThan((words?.y ?? 0) + (words?.height ?? 0));
});

test("settings that can't be read say so, with their age and a way to try again", async ({ page }) => {
  await expect(phone(page)).toBeVisible();
  let isBroken = true;
  await page.route("**/api/settings", (route) =>
    isBroken
      ? route.fulfill({ status: 500, json: { error: { code: "internal", message: "Made up: it is locked." } } })
      : route.continue(),
  );
  await showAgain(page);
  const problem = page.locator(".problem");
  await expect(problem).toContainText("Your settings can't be read. Made up: it is locked. Showing data from");
  await expect(problem.locator("time")).toHaveCount(1);
  await expect(page.locator(".problem + .page")).toBeVisible(); // above the page, where every problem is
  await expect(phone(page).getByRole("button", { name: "Turn on" })).toBeVisible();

  isBroken = false;
  await problem.getByRole("button", { name: "Try again" }).click();
  await expect(problem).toHaveCount(0);
  await expect(page.locator("main")).toBeFocused();
});

test("the help stands apart from the last row", async ({ page }) => {
  const row = await phone(page).getByRole("listitem").last().boundingBox();
  const help = await phone(page).getByText("Any device").boundingBox();
  expect((help?.y ?? 0) - (row?.y ?? 0) - (row?.height ?? 0)).toBe(8);
});
