import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, type Page, test } from "@playwright/test";
import type { BackupAge } from "../../src/web/api-types/BackupAge.ts";
import type { FoundBackup } from "../../src/web/api-types/FoundBackup.ts";
import type { Settings } from "../../src/web/api-types/Settings.ts";
import { startTestApp, type TestApp } from "./start-test-app.ts";

const WIDTHS = [1376, 1280, 1100, 1000, 720, 390, 320];
let app: TestApp;

test.use({ timezoneId: "America/Chicago" });

test.beforeEach(async ({ page }) => {
  app = await startTestApp("window");
  await page.goto(`${app.address}/settings`);
});

test.afterEach(() => app.stop());

const backups = (page: Page) => page.getByRole("region", { name: "Backups" });
const data = (page: Page) => page.getByRole("region", { name: "Your data" });
/** Each row has a place for how it went. Only the one that was used says something. */
const readAnswer = (part: ReturnType<typeof backups>) => part.getByRole("status").filter({ hasText: /./ });
const press = (part: ReturnType<typeof backups>, name: string) =>
  part.getByRole("button", { name, exact: true }).click();

test("a backup is made, and its moment is shown", async ({ page }) => {
  await expect(backups(page)).toContainText("Last backup Tue Oct 6, 7:00 am");
  await app.moveClock("2026-10-06T20:30:00Z");
  await press(backups(page), "Back up now");
  await expect(backups(page)).toContainText("Last backup Tue Oct 6, 3:30");
  await expect(readAnswer(backups(page))).toHaveText("The backup is made.");
  expect(readdirSync(join(app.home, "backups"))).toContain("2026-10-06T20-30-00Z");
});

test("a second folder is chosen with a warning, and an impossible one is refused in words", async ({ page }) => {
  await press(backups(page), "Choose a folder for a second backup");
  const path = backups(page).getByLabel("Folder for the second backup");
  await expect(path).toBeFocused();
  await expect(path).toHaveAccessibleDescription(/It will hold all your course data and scores/);
  await path.fill("\\\\server\\share");
  await press(backups(page), "Use this folder");
  await expect(backups(page).getByRole("alert")).toContainText("A network folder doesn't work here.");
  await expect(path).toHaveValue("\\\\server\\share");
  await path.fill(app.home);
  await press(backups(page), "Use this folder");
  await expect(backups(page).getByRole("alert")).toContainText("inside the app's own data folder");

  const second = await startTestApp("phone"); // only for a folder that goes away again
  try {
    await path.fill(second.home);
    await press(backups(page), "Use this folder");
    await expect(readAnswer(backups(page))).toHaveText("The second backup is made.");
    await expect(path).toHaveCount(0);
    await expect(backups(page).getByRole("heading")).toBeFocused();
    await expect(backups(page)).toContainText(`In ${second.home}`);
    expect(existsSync(join(second.home, "study-app-backups"))).toBe(true);
    await press(backups(page), "Stop using it");
    await expect(backups(page)).toContainText("None. If this PC breaks");
  } finally {
    await second.stop();
  }
});

test("a backup is restored, and the app comes back with the data of then", async ({ page }) => {
  await app.moveClock("2026-10-06T20:30:00Z");
  await press(page.getByRole("region", { name: "Phone" }), "Turn on");
  await expect(page.getByRole("button", { name: "Turn off" })).toBeVisible();

  await press(backups(page), "Choose a backup");
  await expect(backups(page).getByLabel("Backup", { exact: true })).toBeFocused();
  await expect(backups(page).getByRole("option")).toHaveText(["Tue Oct 6, 7:00 am", "Another folder"]);
  await expect(backups(page)).toContainText("what you did after it is gone");
  await press(backups(page), "Restore this backup");
  await expect(readAnswer(backups(page))).toHaveText("The app restarts now and opens again by itself.");

  await app.restart();
  await page.goto(`${app.address}/settings`);
  await expect(page.getByRole("button", { name: "Turn on" })).toBeVisible();
  await expect(backups(page)).toContainText("Last restored Tue Oct 6, 3:30"); // when it was asked for
});

test("a backup in another folder is typed, and a wrong one is refused in words", async ({ page }) => {
  await press(backups(page), "Choose a backup");
  await backups(page).getByLabel("Backup", { exact: true }).selectOption("Another folder");
  const path = backups(page).getByLabel("Folder of the backup");
  await path.fill(app.home);
  await press(backups(page), "Restore this backup");
  await expect(backups(page).getByRole("alert")).toContainText("Nothing was restored. This folder is no backup");
  await path.fill(join(app.home, "backups", "2026-10-06T12-00-00Z"));
  await press(backups(page), "Restore this backup");
  await expect(readAnswer(backups(page))).toContainText("The app restarts now");
});

test("everything is exported, and the folder can be opened", async ({ page }) => {
  await expect(data(page).getByRole("button", { name: /Open the folder/ })).toHaveCount(0);
  await press(data(page), "Export");
  const folder = join(app.home, "exports", "2026-10-06T12-00-00Z");
  await expect(readAnswer(data(page))).toHaveText(`The export is in ${folder}.`);
  expect(existsSync(join(folder, "setting.json"))).toBe(true);
  const opened = page.waitForRequest("**/api/open");
  await press(data(page), "Open the folder with the exports");
  expect((await opened).postDataJSON()).toEqual({ folder: "exports" });
});

test("everything is deleted only after the word was typed, and the app is empty then", async ({ page }) => {
  await press(page.getByRole("region", { name: "Phone" }), "Turn on");
  await expect(page.getByRole("button", { name: "Turn off" })).toBeVisible();
  await press(data(page), "Delete...");
  await expect(data(page)).toContainText("Only a backup can bring it back.");
  const tick = data(page).getByRole("checkbox", { name: /Also delete the backups/ });
  await expect(tick).not.toBeChecked();
  await tick.check();
  await expect(data(page)).toContainText("The app can't bring it back then.");

  const word = data(page).getByLabel("Type DELETE to confirm");
  await word.fill("delete");
  await press(data(page), "Delete everything");
  await expect(data(page).getByRole("alert")).toHaveText(
    "Nothing was deleted. Type the word DELETE in capital letters.",
  );
  expect(existsSync(join(app.home, "pending.json"))).toBe(false);
  await word.fill("DELETE");
  await press(data(page), "Delete everything");
  await expect(readAnswer(data(page))).toContainText("The app restarts now");

  await app.restart();
  await page.goto(`${app.address}/settings`);
  await expect(page.getByRole("button", { name: "Turn on" })).toBeVisible();
  expect(readdirSync(join(app.home, "backups"))).toHaveLength(1); // the first of the new data
  expect(existsSync(join(app.home, "exports"))).toBe(false);
});

test("before everything is deleted, the page says that saved copies of course files stay, and where", async ({
  page,
}) => {
  await press(data(page), "Delete...");
  await expect(data(page)).not.toContainText("Copies of course files");
  await expect(data(page).getByRole("button", { name: /Open the folder/ })).toHaveCount(0);
  const copies = join(app.home, "exports", "files");
  mkdirSync(copies, { recursive: true });
  writeFileSync(join(copies, "Reading.pdf"), "made up");
  await page.reload();
  await press(data(page), "Delete...");
  await expect(data(page)).toContainText(`Copies of course files that you saved stay in ${copies}. Delete them there.`);
  await press(data(page), "Open the folder with the exports");
  await expect(readAnswer(data(page))).toHaveText("The folder is open.");
});

test("the dangerous parts close again, and the keyboard goes on from their heading", async ({ page }) => {
  for (const [part, name] of [
    [backups(page), "Choose a folder for a second backup"],
    [backups(page), "Choose a backup"],
    [data(page), "Delete..."],
  ] as const) {
    const button = part.getByRole("button", { name, exact: true });
    await button.click();
    await expect(button).toHaveAttribute("aria-expanded", "true");
    // Below its row and as wide as it, not squeezed in beside the button.
    const row = part.getByRole("listitem").filter({ has: page.locator(".fields") });
    const [outside, inside] = [await row.boundingBox(), await row.locator(".fields").boundingBox()];
    expect(inside?.width).toBe(outside?.width);
    await press(part, "Cancel");
    await expect(button).toHaveAttribute("aria-expanded", "false");
    await expect(part.getByRole("heading")).toBeFocused();
  }
});

test("a late backup is told in bold, with what is missing on this PC, and nothing scrolls sideways", async ({
  page,
}) => {
  const deep = `C:\\${"a-long-name-of-a-folder\\".repeat(8)}${"b".repeat(80)}`;
  const settings: Settings = {
    pc: null,
    phone: { is_on: false, approved: null, waiting: [] },
    backup: {
      folder: deep,
      second_folder: deep,
      restored_at: "2026-10-05T12:00:00Z",
      old_data: [],
      saved_copies: null,
      missing_secrets: ["Canvas token", "AI key"],
    },
  };
  const ages: BackupAge[] = [
    { is_second: false, last_good_at: "2026-10-01T20:30:00Z", is_late: true },
    { is_second: true, last_good_at: null, is_late: false },
  ];
  const found: FoundBackup[] = [{ path: deep, made_at: "2026-10-01T20:30:00Z", app_version: "0.1.0", is_second: true }];
  await page.route("**/api/settings", (route) => route.fulfill({ json: settings }));
  await page.route("**/api/backups", (route) => route.fulfill({ json: found }));
  await page.route("**/api/health", async (route) => {
    const health = await (await route.fetch()).json();
    await route.fulfill({ json: { ...health, backups: ages } });
  });
  await page.reload();
  await expect(backups(page).locator(".urgent")).toHaveText("The last backup is from Thu Oct 1, 3:30");
  await expect(backups(page)).toContainText("No backup yet");
  await expect(backups(page)).toContainText("Missing on this PC: Canvas token, AI key.");
  await press(backups(page), "Choose a backup");
  await backups(page).getByLabel("Backup", { exact: true }).selectOption("Another folder");
  await press(data(page), "Delete...");
  for (const width of WIDTHS) {
    await page.setViewportSize({ width, height: 600 });
    const sideways = await page.evaluate(() =>
      [document.documentElement, document.querySelector("main")].map((part) =>
        part ? part.scrollWidth - part.clientWidth : -1,
      ),
    );
    expect(sideways, `${width} px`).toEqual([0, 0]);
    for (const button of await page.locator("main").getByRole("button").all()) {
      const box = await button.boundingBox();
      expect(box?.height, `${width} px`).toBeGreaterThanOrEqual(width <= 704 ? 44 : 34);
      expect((box?.x ?? width) + (box?.width ?? 0), `${width} px`).toBeLessThanOrEqual(width);
    }
  }
});
