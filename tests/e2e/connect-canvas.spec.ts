import { expect, type Page, test } from "@playwright/test";
import { startTestApp, type TestApp } from "./start-test-app.ts";

/** Those of `tests/support/fake_canvas/state.rs`. */
const TOKEN_OF_SAM = "made-up-token-of-sam";
const TOKEN_OF_KIM = "made-up-token-of-kim";
const WIDTHS = [1376, 1280, 1100, 1000, 720, 390, 320];
let app: TestApp;

test.use({ timezoneId: "America/Chicago" });
test.afterEach(() => app.stop());

async function open(page: Page, caller: "window" | "phone" = "window") {
  app = await startTestApp(caller);
  await page.goto(app.address);
}

const address = (page: Page) => page.getByLabel("Address of your school's Canvas");
const token = (page: Page) => page.getByLabel("Token", { exact: true });
const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();

async function checkAddress(page: Page) {
  await address(page).fill(await app.findCanvas());
  await press(page, "Check the address");
  await expect(page.getByText("Canvas answers at 127.0.0.1.")).toBeVisible();
}

/** What Settings hears about the connection, changed. */
const changeConnection = (page: Page, change: object) =>
  page.route("**/api/canvas", async (route) => {
    const info = await (await route.fetch()).json();
    Object.assign(info.connection, change);
    await route.fulfill({ json: info });
  });

const failWith = (page: Page, path: string, code: string, message: string) =>
  page.route(`**${path}`, (route) => route.fulfill({ status: 502, json: { error: { code, message } } }));

async function connect(page: Page) {
  await checkAddress(page);
  await token(page).fill(TOKEN_OF_SAM);
  await press(page, "Connect");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Hello, Sam Example");
}

test("without Canvas the first page connects it, and then the courses are chosen", async ({ page }) => {
  await open(page);
  await expect(page).toHaveTitle("Connect Canvas - Project COM");
  const steps = page.getByRole("heading", { level: 2 });
  await expect(steps).toHaveText([/^1\. /, /^2\. /, /^3\. /, "Used this app before?"]);

  const openPage = page.getByRole("button", { name: "Open that page in Canvas" });
  await expect(openPage).toHaveAttribute("aria-disabled", "true");
  const canvas = await app.findCanvas();
  await address(page).fill(`${canvas}/courses/1`);
  await press(page, "Check the address");
  await expect(page.getByRole("status").filter({ hasText: "127.0.0.1" })).toHaveText("Canvas answers at 127.0.0.1.");
  // The app opens only the address that was checked, and never what is typed after that.
  await page.route("**/api/open", (route) => route.fulfill({ status: 200 }));
  const opened = page.waitForRequest("**/api/open");
  await openPage.click();
  expect((await opened).postDataJSON()).toEqual({ url: `${canvas}/profile/settings` });
  await address(page).fill("another.example");
  await expect(openPage).toHaveAttribute("aria-disabled", "true");

  await connect(page);
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
  await expect(page).toHaveTitle("Choose courses - Project COM");
  await expect(page.getByRole("checkbox", { name: /BIO 101/ })).toBeChecked();
});

test("a token is hidden, is not kept in the page, and never comes back", async ({ page }) => {
  await open(page);
  await expect(token(page)).toHaveAttribute("type", "password");
  await expect(token(page)).toHaveAttribute("autocomplete", "off");
  await checkAddress(page);
  await token(page).fill("made-up-token-nobody-has");
  await press(page, "Connect");
  await expect(page.getByRole("alert")).toContainText("Copy it again");
  await expect(token(page)).toHaveValue("");
  await expect(token(page)).toBeFocused();
  expect(await page.content()).not.toContain("made-up-token");
});

test("each reason why it doesn't work is told in words", async ({ page }) => {
  await open(page);
  await address(page).fill("schol.instructure.com");
  await press(page, "Check the address");
  await expect(page.getByRole("alert")).toContainText("There is no schol.instructure.com on the internet.");
  await expect(address(page)).toHaveAttribute("aria-invalid", "true");
  await expect(address(page)).toHaveAccessibleDescription(/There is no schol/);

  await checkAddress(page);
  await press(page, "Connect");
  await expect(page.getByRole("alert")).toContainText("This is not a whole token.");
  await expect(token(page)).toHaveAccessibleDescription(/not a whole token/);
});

test("a mistake in another field never costs the pasted token", async ({ page }) => {
  await open(page);
  let sent = 0;
  page.on("request", (request) => {
    if (request.url().endsWith("/api/canvas/connect")) sent += 1;
  });
  await token(page).fill(TOKEN_OF_SAM);
  const button = page.getByRole("button", { name: "Connect", exact: true });
  await expect(button).toHaveAttribute("aria-disabled", "true");
  await expect(page.getByText("First check the address in step 1.")).toBeVisible();
  await button.click({ force: true }); // a person can press it, and Playwright waits
  await token(page).press("Enter");
  await expect(token(page)).toHaveValue(TOKEN_OF_SAM);

  await checkAddress(page);
  const day = page.getByLabel("Expires on");
  for (const [typed, words] of [
    ["", "Enter the day"],
    ["2026-10-01", "must be after today"],
  ] as const) {
    await day.fill(typed);
    await press(page, "Connect");
    await expect(page.getByRole("alert")).toContainText(words);
    await expect(day).toHaveAttribute("aria-invalid", "true");
    await expect(day).toHaveAccessibleDescription(new RegExp(words));
    await expect(day).toBeFocused();
    await expect(token(page)).not.toHaveAttribute("aria-invalid", "true");
    await expect(token(page)).toHaveValue(TOKEN_OF_SAM);
  }
  await day.fill("2026-11-04");
  await expect(page.getByRole("alert")).toHaveCount(0);
  expect(sent).toBe(0);
  await press(page, "Connect");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Hello, Sam Example");
});

test("Enter checks the address, and sends the token", async ({ page }) => {
  await open(page);
  await address(page).fill(await app.findCanvas());
  await address(page).press("Enter");
  await expect(page.getByText("Canvas answers at 127.0.0.1.")).toBeVisible();
  await token(page).fill(TOKEN_OF_SAM);
  await token(page).press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Hello, Sam Example");
});

test("the day of expiry is 30 days away, and a later one gets a gentle warning", async ({ page }) => {
  await open(page);
  const day = page.getByLabel("Expires on");
  await expect(day).toHaveValue(/^2026-11-0[45]$/); // by the clock of this PC
  const warning = page.getByText("Canvas usually ends a student's token after 30 days");
  await expect(warning).toHaveCount(0);
  await day.fill("2027-03-01");
  await expect(warning).toBeVisible();
});

test("a backup can be restored from the first page", async ({ page }) => {
  await open(page);
  const side = page.getByRole("complementary");
  await side.getByRole("button", { name: "Choose a backup" }).click();
  await expect(side.getByLabel("Backup", { exact: true })).toBeFocused();
  await side.getByRole("button", { name: "Restore this backup" }).click();
  await expect(side.getByRole("status")).toContainText("The app restarts now");
});

test("the phone says where Canvas is connected, and asks for nothing", async ({ page }) => {
  await open(page, "phone");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Connect Canvas");
  await expect(page.getByText("in the app on your PC")).toBeVisible();
  await expect(page.locator("main").getByRole("textbox")).toHaveCount(0);
  await expect(page.locator("main").getByRole("button")).toHaveCount(0);
});

test("the token is replaced in Settings, and one of another person is refused", async ({ page }) => {
  await open(page);
  await connect(page);
  await page.getByRole("link", { name: "Settings" }).click();
  const canvas = page.getByRole("region", { name: "Canvas" });
  await expect(canvas).toContainText("Connected to 127.0.0.1");
  await expect(canvas).toContainText("Synced just now");
  await press(page, "Replace token");
  await expect(token(page)).toBeFocused();
  await expect(address(page)).toHaveCount(0);
  await expect(canvas).toContainText("The app sends it to 127.0.0.1 and nowhere else.");
  await expect(canvas).toContainText("The old one works until the new one does.");
  await token(page).fill(TOKEN_OF_KIM);
  await press(page, "Use this token");
  await expect(canvas.getByRole("alert")).toContainText("another person in Canvas. Nothing was changed.");

  await token(page).fill(TOKEN_OF_SAM);
  await page.getByLabel("Expires on").fill("2026-10-20");
  await press(page, "Use this token");
  await expect(canvas.getByRole("status").filter({ hasText: /./ })).toHaveText("The new token works.");
  await expect(token(page)).toHaveCount(0);
  await expect(canvas.getByRole("heading")).toBeFocused();
  await expect(canvas).toContainText(/The token expires on Tue Oct 20(, 2026)?/); // the browser has the real clock
});

test("a token that doesn't work any more isn't said to work", async ({ page }) => {
  await open(page);
  await connect(page);
  for (const change of [{ state: "expired" }, { state: "offline" }, { expires_on: "2026-10-05" }]) {
    await page.unrouteAll();
    await changeConnection(page, change);
    await page.goto(`${app.address}/settings`);
    await press(page, "Replace token");
    await expect(page.getByText("and nowhere else.")).toBeVisible();
    await expect(page.getByText("The old one works")).toHaveCount(0);
  }
});

test("without a token for the saved address the student types the address", async ({ page }) => {
  await open(page);
  await connect(page);
  const saved = { origin: "https://evil.example", host: "evil.example", token_page: "https://evil.example/login" };
  const bad = { state: "expired", words: "Made up: the address is another one.", is_problem: true };
  await changeConnection(page, { address: saved, needs_address: true, expires_on: null, ...bad });
  await page.goto(`${app.address}/settings`);
  const canvas = page.getByRole("region", { name: "Canvas" });
  await press(page, "Replace token");
  await expect(address(page)).toBeFocused();
  await expect(address(page)).toHaveValue("");
  await expect(canvas).toContainText("Open your school's Canvas yourself");
  await expect(canvas.getByRole("link")).toHaveCount(0);
  expect(await canvas.innerHTML()).not.toContain("evil.example");

  await failWith(page, "/api/canvas/token", "wrong_address", "Made up: another address.");
  await address(page).fill("school.example");
  await token(page).fill(TOKEN_OF_SAM);
  const sent = page.waitForRequest("**/api/canvas/token");
  await token(page).press("Enter");
  expect((await sent).postDataJSON()).toMatchObject({ address: "school.example", token: TOKEN_OF_SAM });
  await expect(address(page)).toHaveAccessibleDescription(/Made up: another address/);
  await expect(address(page)).toBeFocused();
  await expect(canvas.getByRole("alert")).toHaveCount(1);
  await expect(token(page)).not.toHaveAttribute("aria-invalid", "true");
  await expect(token(page)).toHaveValue(TOKEN_OF_SAM);
});

test("a saved address that is none leaves only the words that say so", async ({ page }) => {
  await open(page);
  await connect(page);
  const words = "Made up: it can't be used.";
  const bad = { state: "expired", words, is_problem: true };
  await changeConnection(page, { address: null, needs_address: true, expires_on: null, ...bad });
  await page.goto(`${app.address}/settings`);
  const canvas = page.getByRole("region", { name: "Canvas" });
  await expect(page.locator("main .problem")).toContainText(words);
  await expect(canvas.getByRole("button")).toHaveCount(0);
});

test("the token stays in its field until Canvas has decided about it", async ({ page }) => {
  await open(page);
  const table = [
    ["canvas_busy", TOKEN_OF_SAM],
    ["offline", TOKEN_OF_SAM],
    ["internal", TOKEN_OF_SAM],
    ["login_refused", ""],
    ["different_canvas_user", ""],
    ["bad_request", ""],
  ] as const;
  const tryAll = async (path: string, button: string) => {
    for (const [code, left] of table) {
      await failWith(page, path, code, `Made up: ${code}`);
      await token(page).fill(TOKEN_OF_SAM);
      await press(page, button);
      await expect(page.getByRole("alert")).toHaveText(`Made up: ${code}`);
      await expect(token(page)).toBeFocused();
      await expect(token(page), code).toHaveValue(left);
    }
    await page.unroute(`**${path}`);
  };
  await checkAddress(page);
  await tryAll("/api/canvas/connect", "Connect");
  await connect(page);
  await page.goto(`${app.address}/settings`);
  await press(page, "Replace token");
  await tryAll("/api/canvas/token", "Use this token");
});

test("the address can't be changed while it is checked", async ({ page }) => {
  await open(page);
  let answer = () => {};
  const waits = new Promise<void>((resolve) => {
    answer = resolve;
  });
  await page.route("**/api/canvas/check-address", async (route) => {
    await waits;
    await route.continue();
  });
  await address(page).fill(await app.findCanvas());
  await address(page).press("Enter");
  await expect(address(page)).not.toBeEditable();
  await expect(address(page)).toBeFocused();
  answer();
  await expect(page.getByText("Canvas answers at 127.0.0.1.")).toBeVisible();
  await expect(address(page)).toBeEditable();
});

test("on the phone Settings says where the token is replaced", async ({ page }) => {
  await open(page, "phone");
  const connection = {
    address: { origin: "https://school.example", host: "school.example", token_page: "https://school.example/x" },
    expires_on: "2026-11-05",
    needs_address: false,
    state: "expired",
    words: "Canvas login expired. Nothing was read yet.",
    age: "Nothing was read yet",
    is_problem: true,
    needs_token: true,
    is_syncing: false,
  };
  const info = { connection, first_expiry: "2026-10-07", usual_expiry: "2026-11-05" };
  await page.route("**/api/canvas", (route) => route.fulfill({ json: info }));
  await page.goto(`${app.address}/settings`);
  const canvas = page.getByRole("region", { name: "Canvas" });
  await expect(canvas).toContainText("Nothing was read yet");
  await expect(canvas).toContainText("Replace it in the app on your PC");
  await expect(canvas.getByRole("button")).toHaveText(["Sync now"]);
});

test("nothing is wider than the page, at any width", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Choose a backup" }).click();
  for (const width of WIDTHS) {
    await page.setViewportSize({ width, height: 800 });
    const main = page.locator("main");
    expect(await main.evaluate((it) => it.scrollWidth - it.clientWidth), `${width} px`).toBe(0);
    const side = page.getByRole("complementary");
    expect(await side.evaluate((it) => it.scrollWidth - it.clientWidth), `${width} px, side`).toBe(0);
  }
});
