import { expect, type Page, type Route, test } from "@playwright/test";
import type { Health } from "../../src/web/api-types/Health.ts";
import type { Settings } from "../../src/web/api-types/Settings.ts";
import { startTestApp, type TestApp } from "./start-test-app.ts";

const WIDTHS = [1376, 1280, 1100, 1000, 720, 390, 320];
/** Without a space or a hyphen, so nothing but the rule of the stylesheet can wrap it. */
const LONG_PATH = `D:\\OneDrive\\Documents\\University\\AutumnSemester2026\\Backups\\${"a".repeat(80)}`;
let app: TestApp;

test.use({ timezoneId: "America/Chicago" });

test.beforeEach(async ({ page }) => {
  app = await startTestApp("window");
  await page.goto(`${app.address}/settings`);
});

test.afterEach(() => app.stop());

const findRow = (page: Page, title: string) =>
  page.getByRole("listitem").filter({ has: page.getByText(title, { exact: true }) });

/** Holds the answer of a route back until the test lets it go. */
async function holdAnswer(page: Page, path: string) {
  let release = () => {};
  const released = new Promise<void>((resolve) => {
    release = resolve;
  });
  let count = 0;
  await page.route(`**${path}`, async (route: Route) => {
    count++;
    await released;
    await route.fulfill({ status: 500, json: { error: { code: "internal", message: "Made up: it failed." } } });
  });
  return { release, count: () => count };
}

const fail = (message: string) => (route: Route) =>
  route.fulfill({ status: 500, json: { error: { code: "internal", message } } });

for (const { title, opener, action, busy, path } of [
  {
    title: "Restore a backup",
    opener: "Choose a backup",
    action: "Restore this backup",
    busy: "Restoring...",
    path: "/api/backups/restore",
  },
  {
    title: "Delete everything",
    opener: "Delete...",
    action: "Delete everything",
    busy: "Deleting...",
    path: "/api/delete-everything",
  },
  {
    title: "Second folder",
    opener: "Choose a folder for a second backup",
    action: "Use this folder",
    busy: "Backing up...",
    path: "/api/backups/second-folder",
  },
]) {
  test(`while "${busy}" runs, nothing looks as if it was cancelled: ${title}`, async ({ page }) => {
    const answer = await holdAnswer(page, path);
    const row = findRow(page, title);
    await row.getByRole("button", { name: opener, exact: true }).click();
    await row.getByRole("button", { name: action, exact: true }).click();
    await expect(row.getByRole("button", { name: busy })).toBeVisible();

    for (const name of ["Cancel", opener]) {
      const button = row.getByRole("button", { name, exact: true });
      await expect(button).toHaveAttribute("aria-disabled", "true");
      await button.click({ force: true });
      await button.press("Enter");
      await expect(row.getByRole("button", { name: busy })).toBeVisible();
    }
    expect(answer.count()).toBe(1);

    answer.release();
    await expect(row.getByRole("alert")).toHaveText("Made up: it failed.");
    const cancel = row.getByRole("button", { name: "Cancel" });
    await expect(cancel).not.toHaveAttribute("aria-disabled");
    await cancel.click();
    await expect(cancel).toHaveCount(0);
  });
}

test("an error goes away when its part is cancelled, and never shows in another one", async ({ page }) => {
  await page.route("**/api/backups/restore", fail("Made up: the restore failed."));
  const restore = findRow(page, "Restore a backup");
  await restore.getByRole("button", { name: "Choose a backup" }).click();
  await restore.getByRole("button", { name: "Restore this backup" }).click();
  await expect(restore.getByRole("alert")).toBeVisible();
  await findRow(page, "Second folder").getByRole("button", { name: "Choose a folder" }).click();
  await expect(findRow(page, "Second folder").getByRole("alert")).toHaveCount(0);

  await restore.getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await restore.getByRole("button", { name: "Choose a backup" }).click();
  await expect(restore.getByLabel("Backup", { exact: true })).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("giving up the second folder closes the part that changes it, so an error isn't shown at that field", async ({
  page,
}) => {
  const settings: Settings = {
    pc: { starts_with_windows: false, data_folder: LONG_PATH },
    phone: { is_on: false, approved: null, waiting: [] },
    backup: {
      folder: "D:\\Study",
      second_folder: "D:\\Backups",
      restored_at: null,
      old_data: [],
      saved_copies: null,
      missing_secrets: [],
    },
  };
  await page.route("**/api/settings", (route) => route.fulfill({ json: settings }));
  await page.route("**/api/backups/second-folder", fail("Made up: it failed."));
  await page.reload();
  const second = findRow(page, "Second folder");
  await second.getByRole("button", { name: "Change" }).click();
  await second.getByRole("button", { name: "Stop using it" }).click();
  await expect(second.getByRole("alert")).toHaveText("Made up: it failed.");
  await expect(second.getByLabel("Folder for the second backup")).toHaveCount(0);
});

test("a result and an error stand in the row whose button was pressed", async ({ page }) => {
  const exporting = findRow(page, "Export everything");
  await exporting.getByRole("button", { name: "Export", exact: true }).click();
  await expect(exporting).toContainText("The export is in ");
  await expect(findRow(page, "Delete everything")).not.toContainText("The export is in ");

  await page.route("**/api/export", fail("Made up: the export failed."));
  await exporting.getByRole("button", { name: "Export", exact: true }).click();
  await expect(exporting.getByRole("alert")).toHaveText("Made up: the export failed.");
  await expect(exporting).not.toContainText("The export is in ");

  await page.route("**/api/backups/now", fail("Made up: the backup failed."));
  const here = findRow(page, "On this PC");
  await here.getByRole("button", { name: "Back up now" }).click();
  await expect(here.getByRole("alert")).toHaveText("Made up: the backup failed.");
});

test("the keyboard starts at the words that say what is deleted, and not at a tick", async ({ page }) => {
  const row = findRow(page, "Delete everything");
  await row.getByRole("button", { name: "Delete..." }).press("Space");
  await expect(row.getByText("This deletes your courses")).toBeFocused();
  await page.keyboard.press("Space");
  await expect(row.getByRole("checkbox")).not.toBeChecked();
});

test("deleting says what stays, and which backup could bring it back", async ({ page }) => {
  const row = findRow(page, "Delete everything");
  await row.getByRole("button", { name: "Delete..." }).click();
  await expect(row).toContainText(
    "Only a backup can bring it back. The last one is from Tue Oct 6, 7:00 am. The app keeps the newest 14, so the old ones go away as new ones come.",
  );
  await row.getByRole("checkbox", { name: "Also delete the backups on this PC and in the second folder" }).check();
  await expect(row).toContainText("The app can't bring it back then. Backups in a folder you used before stay there.");
  await expect(row).not.toContainText("Only a backup");

  await page.route("**/api/health", async (route) => {
    const health: Health = await (await route.fetch()).json();
    health.backups = health.backups.map((age) => ({ ...age, last_good_at: null }));
    await route.fulfill({ json: health });
  });
  await page.reload();
  await row.getByRole("button", { name: "Delete..." }).click();
  await expect(row).toContainText("Only a backup can bring it back. There is no backup yet.");
});

test("a restore says what happens to the settings, to phone access and to the second folder", async ({ page }) => {
  const row = findRow(page, "Restore a backup");
  await row.getByRole("button", { name: "Choose a backup" }).click();
  await expect(row).toContainText("goes back to the moment of this backup, also your settings");
  await expect(row).toContainText("Phone access is off after that, and the second folder stays as it is now.");
});

test("an error is read together with its field", async ({ page }) => {
  await page.route("**/api/backups/restore", fail("Made up: the restore failed."));
  const second = findRow(page, "Second folder");
  await second.getByRole("button", { name: "Choose a folder" }).click();
  await expect(second).toContainText(
    "Use a folder of its own for each PC. Two PCs in one folder delete each other's backups.",
  );
  await second.getByRole("button", { name: "Use this folder" }).click();
  await expect(second.getByRole("textbox")).toHaveAccessibleDescription(/scores.*Enter a full path/);

  const restore = findRow(page, "Restore a backup");
  await restore.getByRole("button", { name: "Choose a backup" }).click();
  await restore.getByRole("button", { name: "Restore this backup" }).click();
  await expect(restore.getByRole("combobox")).toHaveAccessibleDescription("Made up: the restore failed.");
  await restore.getByRole("combobox").selectOption("Another folder");
  await expect(restore.getByRole("textbox")).toHaveAccessibleDescription(/date as its name.*the restore failed/);

  const deleting = findRow(page, "Delete everything");
  await deleting.getByRole("button", { name: "Delete..." }).click();
  await deleting.getByRole("button", { name: "Delete everything" }).click();
  await expect(deleting.getByRole("textbox")).toHaveAccessibleDescription(/deletes your courses.*Nothing was deleted/);
});

test("a list of backups that can't be read can be closed, and stands as wide as its row", async ({ page }) => {
  await page.route("**/api/backups", fail("Made up: the folder is locked."));
  const row = findRow(page, "Restore a backup");
  await row.getByRole("button", { name: "Choose a backup" }).click();
  await expect(row.getByRole("alert")).toContainText(
    "The list of backups can't be read. Made up: the folder is locked.",
  );
  const [outside, inside] = [await row.boundingBox(), await row.locator(".fields").boundingBox()];
  expect(inside?.width).toBe(outside?.width);
  await row.getByRole("button", { name: "Cancel" }).click();
  await expect(row.getByRole("alert")).toHaveCount(0);
});

test("changing the second folder starts with the one of now, and giving it up says what stays", async ({ page }) => {
  const second = await startTestApp("phone"); // only for a folder that goes away again
  try {
    const row = findRow(page, "Second folder");
    await row.getByRole("button", { name: "Choose a folder" }).click();
    await row.getByRole("textbox").fill(second.home);
    await row.getByRole("button", { name: "Use this folder" }).click();
    await row.getByRole("button", { name: "Change" }).click();
    await expect(row.getByRole("textbox")).toHaveValue(second.home);
    await row.getByRole("button", { name: "Stop using it" }).click();
    await expect(row.getByRole("status")).toHaveText("There is no second folder now. The backups in it stay there.");
    await expect(row.getByRole("textbox")).toHaveCount(0);
  } finally {
    await second.stop();
  }
});

test("a long path without a space wraps everywhere, and a time never breaks before its am", async ({ page }) => {
  const settings: Settings = {
    pc: { starts_with_windows: false, data_folder: LONG_PATH },
    phone: { is_on: false, approved: null, waiting: [] },
    backup: {
      folder: LONG_PATH,
      second_folder: LONG_PATH,
      restored_at: "2026-10-05T05:00:00Z", // midnight, the longest words that a time has
      old_data: [LONG_PATH],
      missing_secrets: [],
      saved_copies: LONG_PATH,
    },
  };
  await page.route("**/api/settings", (route) => route.fulfill({ json: settings }));
  await page.route("**/api/health", async (route) => {
    const health: Health = await (await route.fetch()).json();
    health.start_problem = `Made up: look into ${LONG_PATH}.`;
    health.job_problems = [{ name: "backup", message: `Made up: ${LONG_PATH} is full.` }];
    health.backups = [
      { is_second: false, last_good_at: "2026-10-05T05:00:00Z", is_late: true },
      { is_second: true, last_good_at: "2026-10-05T10:00:00Z", is_late: false },
    ];
    await route.fulfill({ json: health });
  });
  await page.route("**/api/backups/now", fail(`Made up: ${LONG_PATH} is full.`));
  await page.route("**/api/backups/second-folder", fail(`Made up: ${LONG_PATH} is full.`));
  await page.route("**/api/export", (route) => route.fulfill({ json: { folder: LONG_PATH, missing_files: 2 } }));
  await page.reload();
  await page.getByRole("button", { name: "Back up now" }).click();
  await page.getByRole("button", { name: "Export", exact: true }).click();
  await page.getByRole("button", { name: "Change for a second backup" }).click();
  await page.getByRole("button", { name: "Use this folder" }).click();
  await expect(page.getByRole("alert")).toHaveCount(2);
  await expect(findRow(page, "Restore a backup")).toContainText(
    `Old data is still in ${LONG_PATH}. It holds course data and scores.`,
  );
  await expect(page.getByText(`The export is in ${LONG_PATH}`)).toBeVisible();
  await page.getByRole("button", { name: "Delete...", exact: true }).click();
  for (const width of WIDTHS) {
    await page.setViewportSize({ width, height: 600 });
    const tooWide = await page.evaluate(() =>
      Array.from(document.querySelectorAll("main *"))
        .filter((part) => !part.closest(".sr-only, .input") && part.getBoundingClientRect().right > innerWidth)
        .map((part) => part.outerHTML.slice(0, 80)),
    );
    expect(tooWide, `${width} px`).toEqual([]);
    // Below its row and not squeezed in beside the buttons.
    for (const title of ["On this PC", "Export everything"]) {
      const row = findRow(page, title);
      const answer = row.getByRole(title === "On this PC" ? "alert" : "status");
      const [outside, inside] = [await row.boundingBox(), await answer.boundingBox()];
      expect(inside?.width, `${width} px`).toBeGreaterThan(Math.min(outside?.width ?? 0, 500) - 1);
    }
    const lines = await page
      .locator("main .rows time")
      .evaluateAll((times) => times.map((it) => it.getClientRects().length));
    expect(lines, `${width} px`).toEqual([1, 1, 1, 1]);
  }
});

test("a row that has nothing to say yet is as high above its words as below them", async ({ page }) => {
  const spaces = await findRow(page, "Export everything").evaluate((row) => {
    const parts = Array.from(row.children).filter((part) => part.textContent !== "");
    const boxes = parts.map((part) => part.getBoundingClientRect());
    const outside = row.getBoundingClientRect();
    const above = Math.min(...boxes.map((box) => box.top)) - outside.top;
    return { above, below: outside.bottom - Math.max(...boxes.map((box) => box.bottom)) };
  });
  expect(Math.abs(spaces.above - spaces.below)).toBeLessThanOrEqual(1);
});

test("starting with Windows is switched where the folder of the data is told", async ({ page }) => {
  const thisPc = page.getByRole("region", { name: "This PC" });
  const row = findRow(page, "Start with Windows");
  await expect(row).toContainText("On, in the background after you sign in");
  await row.getByRole("button", { name: "Turn off" }).click();
  await expect(row.getByRole("status")).toHaveText("The app no longer starts with Windows.");
  await expect(row.getByRole("button", { name: "Turn on" })).toBeFocused();

  // An update or the Task Manager may refuse it, and the words of the app say so in this row.
  await page.route("**/api/settings/autostart", fail("Made up: it failed."));
  await row.getByRole("button", { name: "Turn on" }).click();
  await expect(row.getByRole("alert")).toHaveText("Made up: it failed.");
  await expect(row).toContainText("Off");

  await expect(thisPc).toContainText(`In the folder ${app.home}.`);
  await expect(thisPc).toContainText("If you uninstall the app, this folder stays, and so do the logins");
});
