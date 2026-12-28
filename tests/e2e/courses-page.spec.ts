import { expect, type Locator, type Page, test } from "@playwright/test";
import type { FollowedCourse } from "../../src/web/api-types/FollowedCourse.ts";
import { startTestApp, type TestApp } from "./start-test-app.ts";

const WIDTHS = [1376, 1280, 1100, 1000, 720, 390, 320];
const LONG = "A very long name of a made-up course with Donaudampfschifffahrtsgesellschaftskapitänswitwenrente in it";
let app: TestApp;

test.use({ timezoneId: "America/Denver" });
test.afterEach(() => app.stop());

async function connect(page: Page, caller: "window" | "phone" = "window") {
  app = await startTestApp(caller);
  await page.goto(app.address);
}

const course = (page: Page, name: string | RegExp) => page.getByRole("region", { name });
const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });

/** By keyboard only: Tab until it has the focus. */
async function tabTo(page: Page, goal: Locator) {
  await expect(goal).toBeVisible();
  for (let i = 0; i < 40; i++) {
    if (await goal.evaluate((it) => it === document.activeElement)) return;
    await page.keyboard.press("Tab");
  }
  throw new Error(`the keyboard doesn't reach ${goal}`);
}

test("from connecting to a moved date, at the width of a phone and by keyboard only", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await connect(page);
  await tabTo(page, page.getByLabel("Address of your school's Canvas"));
  await page.keyboard.type(await app.findCanvas());
  await page.keyboard.press("Enter");
  await expect(page.getByText("Canvas answers at")).toBeVisible();
  await tabTo(page, page.getByLabel("Token", { exact: true }));
  await page.keyboard.type("made-up-token-of-sam");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Hello, Sam Example");
  await tabTo(page, button(page, "Save courses"));
  await page.keyboard.press("Enter");

  // The first choice leads to the page, and what the first sync brings shows by itself.
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Courses");
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
  const bio = course(page, "BIO 101 Made-up course");
  await expect(bio).toContainText("3 assignments, 2 modules");
  await expect(bio).toContainText("18 items added");

  await app.moveEssay("2026-10-10T03:59:00Z");
  await tabTo(page, button(page, "Sync now"));
  await page.keyboard.press("Enter");
  await expect(bio.getByRole("listitem").first()).toContainText("Essaydue Fri Oct 9, 9:59 pm, was Thu Oct 8, 9:59 pm");
  await expect(button(page, "Sync now")).toBeFocused();
});

/** Sam is connected and follows both courses, and the first sync is over. */
async function openSynced(page: Page, caller: "window" | "phone" = "window") {
  app = await startTestApp("window");
  const data = { address: await app.findCanvas(), token: "made-up-token-of-sam", expires_on: "2026-11-04" };
  expect((await page.request.post(`${app.address}/api/canvas/connect`, { data })).ok()).toBe(true);
  if (caller === "phone") await page.route("**/api/me", (route) => route.fulfill({ json: { caller } }));
  await page.goto(app.address);
  await button(page, "Save courses").click();
  await expect(course(page, /BIO 101/)).toContainText("18 items added");
}

test("a file opens in Canvas, and the window also saves a copy of it", async ({ page }) => {
  await openSynced(page);
  const bio = course(page, /BIO 101/);
  await expect(bio.getByText("Reading.pdf")).toHaveCount(0);
  await bio.getByRole("button", { name: "Show 5 files of BIO 101", exact: true }).click();
  const reading = bio.getByRole("listitem").filter({ hasText: "Reading.pdf" });
  await expect(reading.getByRole("link", { name: "Open Reading.pdf in Canvas" })).toHaveAttribute(
    "href",
    /\/files\/55$/,
  );
  await reading.getByRole("button", { name: "Save a copy of Reading.pdf" }).click();
  await expect(reading.getByRole("status")).toHaveText("Saved as Reading.pdf in the folder that has just opened.");
  // Canvas has locked this one.
  const locked = bio.getByRole("listitem").filter({ hasText: "Untitled" });
  await locked.getByRole("button").click();
  await expect(locked.getByRole("alert")).toBeVisible();
  await expect(reading.getByRole("alert")).toHaveCount(0);
});

test("the phone has the link to Canvas and no copy", async ({ page }) => {
  await openSynced(page, "phone");
  const bio = course(page, /BIO 101/);
  await bio.getByRole("button", { name: "Show 5 files of BIO 101", exact: true }).click();
  await expect(bio.getByRole("link", { name: "Open Reading.pdf in Canvas" })).toBeVisible();
  await expect(bio.getByRole("button", { name: /Save/ })).toHaveCount(0);
});

test("the choice of courses can be reached and left again", async ({ page }) => {
  await openSynced(page);
  await page.getByRole("link", { name: "Choose courses" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Choose courses" })).toBeFocused();
  await page.getByRole("checkbox", { name: "ART 102" }).uncheck();
  await button(page, "Save courses").click();
  await expect(page.getByText("Saved. The app follows 1 course.")).toBeVisible();
  await page.getByRole("link", { name: "Back to your courses" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Courses" })).toBeFocused();
  await expect(course(page, /BIO 101/)).toBeVisible();
  await expect(course(page, /ART 102/)).toHaveCount(0);
});

const make = (number: number, more: Partial<FollowedCourse>): FollowedCourse => ({
  id: `made-up-${number}`,
  name: "ART 102 Made-up course",
  short_name: "ART 102",
  color: number,
  read_at: "2026-10-06T21:30:00Z",
  content: "",
  gaps: [],
  changes: [],
  files: [],
  ...more,
});

const FULL = make(1, {
  name: LONG,
  content: "24 assignments, 14 modules, 32 pages, 300 files, 18 announcements, 1 syllabus, 40 calendar events",
  gaps: ["Closed in Canvas for students: modules, pages.", "Not read last time: files. The app tries again by itself."],
  changes: Array.from({ length: 60 }, (_, index) => ({
    at: "2026-10-06T21:30:00Z",
    title: index ? `Lab report ${index}` : LONG,
    words: "due Fri Oct 9, 11:59 pm, was Wed Oct 7, 11:59 pm",
  })),
  files: Array.from({ length: 300 }, (_, index) => ({
    id: `file-${index}`,
    name: index ? `Slides ${index}.pdf` : `${LONG}.pdf`,
    web_url: index === 2 ? null : "https://canvas.example/files/1",
    can_be_saved: index !== 1,
    is_removed: index === 2,
    note:
      index === 1
        ? "The app doesn't store video or audio. Open it in Canvas instead."
        : index === 2
          ? "removed in Canvas"
          : null,
  })),
});

async function show(page: Page, courses: FollowedCourse[]) {
  app = await startTestApp("window");
  const connection = {
    address: null,
    needs_address: false,
    expires_on: null,
    state: "working",
    words: "Synced 12 min ago",
    age: "Synced 12 min ago",
    is_problem: false,
    needs_token: false,
    is_syncing: false,
  };
  const info = { connection, first_expiry: "2026-10-07", usual_expiry: "2026-11-05" };
  await page.route("**/api/canvas", (route) => route.fulfill({ json: info }));
  await page.route("**/api/courses/followed", (route) => route.fulfill({ json: courses }));
  await page.goto(app.address);
  return connection;
}

test("long lists show their first rows, the rest when it is asked for, and fit at every width", async ({ page }) => {
  const gaps = ["Not read last time: files."];
  await show(page, [FULL, make(2, {}), make(3, { name: "MAT 90 Made-up course", gaps })]);
  const full = course(page, LONG);
  await expect(full.getByRole("listitem")).toHaveCount(5);
  await full.getByRole("button", { name: "Show the last 60 changes of ART 102", exact: true }).click();
  await expect(full.getByRole("listitem")).toHaveCount(60);
  await full.getByRole("button", { name: "Show 299 files and 1 removed of ART 102", exact: true }).click();
  await expect(full.getByRole("listitem")).toHaveCount(360);
  await expect(full.getByRole("button", { name: /^Save/ })).toHaveCount(299);
  await expect(full.getByRole("link")).toHaveCount(299);
  const empty = course(page, "ART 102 Made-up course");
  await expect(empty).toContainText("Nothing was found in it.");
  await expect(empty.getByRole("list")).toHaveCount(0);
  await expect(course(page, /MAT 90/)).toContainText("Nothing found so far. Read");
  for (const width of WIDTHS) {
    await page.setViewportSize({ width, height: 800 });
    const main = page.locator("main");
    expect(await main.evaluate((it) => it.scrollWidth - it.clientWidth), `${width} px`).toBe(0);
  }
  await full.getByRole("button", { name: "Hide 299 files and 1 removed of ART 102", exact: true }).click();
  await full.getByRole("button", { name: "Show fewer changes of ART 102", exact: true }).click();
  await expect(full.getByRole("listitem")).toHaveCount(5);
});

test("a course that was never read says so, and says when it is being read", async ({ page }) => {
  const connection = await show(page, [make(1, { read_at: null })]);
  await expect(course(page, /ART 102/)).toContainText("Not read yet.");
  await expect(course(page, /ART 102/)).not.toContainText("Nothing was found");
  connection.is_syncing = true;
  await page.reload();
  await expect(course(page, /ART 102/)).toContainText("The first sync is under way.");
});

test("if the courses can't be read, the page says why and tries again", async ({ page }) => {
  await show(page, [FULL]);
  await expect(course(page, LONG)).toBeVisible();
  const error = { code: "internal", message: "Made up: the disk is gone." };
  await page.route("**/api/courses/followed", (route) => route.fulfill({ status: 500, json: { error } }));
  await page.reload();
  await expect(page.getByRole("alert")).toContainText("Your courses can't be shown. Made up: the disk is gone.");
  await page.route("**/api/courses/followed", (route) => route.fulfill({ json: [FULL] }));
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("alert")).toHaveCount(0);
});
