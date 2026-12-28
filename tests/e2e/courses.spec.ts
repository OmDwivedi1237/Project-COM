import { expect, type Page, test } from "@playwright/test";
import type { Course } from "../../src/web/api-types/Course.ts";
import { startTestApp, type TestApp } from "./start-test-app.ts";

const WIDTHS = [1376, 1280, 1100, 1000, 720, 390, 320];
let app: TestApp;

test.afterEach(() => app.stop());

/** Sam is connected already. */
async function open(page: Page) {
  app = await startTestApp("window");
  const data = { address: await app.findCanvas(), token: "made-up-token-of-sam", expires_on: "2026-11-04" };
  const answer = await page.request.post(`${app.address}/api/canvas/connect`, { data });
  expect(answer.ok()).toBe(true);
  await page.goto(`${app.address}/courses/choose`);
}

const tick = (page: Page, name: string) => page.getByRole("checkbox", { name });
const shortName = (page: Page, name: string) => page.getByRole("textbox", { name: `Short name of ${name}` });
const save = (page: Page) => page.getByRole("button", { name: "Save courses" });
const answers = (page: Page) => page.locator("main").getByRole("status").filter({ hasText: /./ });

test("classes of now are ticked, with the reason, and nothing is saved before the button", async ({ page }) => {
  await open(page);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Choose courses");
  await expect(tick(page, "BIO 101")).toBeChecked();
  await expect(page.getByRole("listitem").filter({ hasText: "ART 102" })).toContainText("Fall 2026, runs until Dec 17");
  await expect(page.getByText("1 more course that it can't show yet")).toBeVisible();
  await expect(answers(page)).toHaveText("Not saved yet.");

  await tick(page, "ART 102").uncheck();
  await expect(shortName(page, "ART 102")).toHaveCount(0);
  await shortName(page, "BIO 101").fill("Bio");
  await save(page).click();
  await expect(answers(page)).toHaveText("Saved. The app follows 1 course.");
  await page.reload();
  await expect(tick(page, "ART 102")).not.toBeChecked();
  await expect(shortName(page, "BIO 101")).toHaveValue("Bio");
  await expect(save(page)).toHaveAttribute("aria-disabled", "true");
});

test("older courses come only when they are asked for, and can be followed", async ({ page }) => {
  await open(page);
  await expect(tick(page, "BIO 101")).toBeVisible();
  await expect(tick(page, "MAT 90")).toHaveCount(0);
  const older = page.getByRole("button", { name: "Show older courses" });
  await older.click();
  await expect(page.getByRole("listitem").filter({ hasText: "MAT 90" })).toContainText("Canvas lists it as finished");
  await tick(page, "MAT 90").check();
  await save(page).click();
  await expect(answers(page)).toHaveText("Saved. The app follows 3 courses.");
  await page.reload();
  await expect(tick(page, "MAT 90")).toBeChecked();
});

test("a short name that can't be saved is told, and what was typed stays", async ({ page }) => {
  await open(page);
  await shortName(page, "BIO 101").fill(" ");
  await save(page).click();
  const field = shortName(page, "BIO 101");
  await expect(page.locator(".save-bar").getByRole("alert")).toContainText("The short name of BIO 101");
  await expect(field).toHaveValue(" ");
  await expect(field).toHaveAttribute("aria-invalid", "true");
  await expect(field).toHaveAccessibleDescription("Enter a short name.");
  await expect(shortName(page, "ART 102")).not.toHaveAttribute("aria-invalid", "true");
  await expect(field).toHaveAttribute("maxlength", "40");
  await field.fill("Bio");
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("if Canvas can't be read, the stored courses stay and it can be tried again", async ({ page }) => {
  await open(page);
  await expect(tick(page, "BIO 101")).toBeVisible();
  const error = { code: "offline", message: "Made up: no internet." };
  await page.route("**/api/courses/read", (route) => route.fulfill({ status: 503, json: { error } }));
  await page.reload();
  await expect(page.getByRole("alert")).toContainText("Made up: no internet.");
  await expect(tick(page, "BIO 101")).toBeVisible();
  await page.unroute("**/api/courses/read");
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("while Canvas is asked for older courses, nobody is told that there are none", async ({ page }) => {
  await open(page);
  await expect(page.getByText("1 more course that it can't show yet")).toBeVisible();
  let answer = () => {};
  const waits = new Promise<void>((resolve) => {
    answer = resolve;
  });
  await page.route("**/api/courses/read", async (route) => {
    await waits;
    await route.fulfill({ json: { unreadable: 0 } });
  });
  const older = page.getByRole("region", { name: "Older courses" });
  await older.getByRole("button", { name: "Show older courses" }).click();
  await expect(older.getByRole("status")).toHaveText("Asking Canvas for your older courses...");
  await expect(page.getByText("Canvas lists no older courses.")).toHaveCount(0);
  answer();
  await expect(older.getByText("Canvas lists no older courses.")).toBeVisible();
  await expect(older.getByRole("status")).toHaveCount(0);
});

test("each list has its own problem and its own count", async ({ page }) => {
  await open(page);
  const current = page.getByRole("region", { name: "Your courses" });
  const older = page.getByRole("region", { name: "Older courses" });
  await expect(current).toContainText("1 more course that it can't show yet");
  const error = { code: "offline", message: "Made up: no internet." };
  await page.route("**/api/courses/read", (route) => route.fulfill({ status: 503, json: { error } }));
  await older.getByRole("button", { name: "Show older courses" }).click();
  await expect(older.getByRole("alert")).toContainText("Made up: no internet.");
  await expect(current.getByRole("alert")).toHaveCount(0);
  await expect(current).toContainText("1 more course that it can't show yet");
  await page.unroute("**/api/courses/read");
  await older.getByRole("button", { name: "Try again" }).click();
  await expect(older.getByRole("listitem")).toContainText("MAT 90");
  await expect(older.getByRole("alert")).toHaveCount(0);
});

test("no courses at all is told in one sentence", async ({ page }) => {
  await page.route("**/api/courses", (route) => route.fulfill({ json: [] }));
  await page.route("**/api/courses/read", (route) => route.fulfill({ json: { unreadable: 0 } }));
  await open(page);
  await expect(page.getByText("Canvas lists no courses for you right now.")).toBeVisible();
  await expect(save(page)).toHaveCount(0);
});

const make = (number: number, course: Partial<Course>): Course => ({
  id: `made-up-${number}`,
  name: "Seminar",
  short_name: "SEM",
  color: (number % 8) + 1,
  term_name: "Fall 2026",
  is_ticked: true,
  is_chosen: false,
  is_older: false,
  reason: "runs until Dec 17",
  ...course,
});

test("the bar with the button never covers what has the focus", async ({ page }) => {
  const courses = Array.from({ length: 20 }, (_, index) => make(index, { is_older: index > 4 }));
  await page.route("**/api/courses", (route) => route.fulfill({ json: courses }));
  await page.setViewportSize({ width: 640, height: 560 });
  await open(page);
  await page.getByRole("button", { name: "Show 15 older courses" }).click();
  await tick(page, "Seminar").first().focus();
  // 20 courses with two controls each, and the button between them. Then comes the bar.
  for (let i = 0; i < 41; i++) {
    const space = await page.evaluate(() => {
      const [focused, bar] = [document.activeElement, document.querySelector(".save-bar")];
      return focused && bar && bar.getBoundingClientRect().top - focused.getBoundingClientRect().bottom;
    });
    expect(space, `stop ${i}`).toBeGreaterThanOrEqual(0);
    await page.keyboard.press("Tab");
  }
  await expect(save(page)).toBeFocused();
});

test("long and equal names and 200 old courses fit at every width", async ({ page }) => {
  const long = "A very long name of a made-up course with Donaudampfschifffahrtsgesellschaftskapitänswitwenrente in it";
  const old = Array.from({ length: 200 }, (_, index) =>
    make(index + 10, { is_older: true, is_ticked: false, reason: "ended in May" }),
  );
  const courses = [make(1, { name: long, short_name: "x".repeat(40) }), make(2, {}), make(3, {}), ...old];
  await page.route("**/api/courses", (route) => route.fulfill({ json: courses }));
  await open(page);
  await page.getByRole("button", { name: "Show 200 older courses" }).click();
  await expect(page.getByRole("checkbox")).toHaveCount(203);
  for (const width of WIDTHS) {
    await page.setViewportSize({ width, height: 800 });
    const main = page.locator("main");
    expect(await main.evaluate((it) => it.scrollWidth - it.clientWidth), `${width} px`).toBe(0);
    await expect(save(page)).toBeInViewport(); // also in the middle of 200 rows
  }
});
