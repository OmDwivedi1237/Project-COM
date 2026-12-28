import { expect, test } from "@playwright/test";
import { startTestApp, type TestApp } from "./start-test-app.ts";

let app: TestApp;

test.afterEach(() => app.stop());

for (const caller of ["window", "phone"] as const) {
  test(`the page shows what the engine says to the ${caller}, at the time of a clock that tests move`, async ({
    page,
  }) => {
    app = await startTestApp(caller);
    await page.goto(app.address);
    await expect(page.locator("time")).toHaveText("2026-10-06T12:00:00Z");

    await app.moveClock("2026-10-09T07:30:00Z");
    await page.reload();
    await expect(page.locator("time")).toHaveText("2026-10-09T07:30:00Z");
  });
}
