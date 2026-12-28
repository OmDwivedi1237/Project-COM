import { defineConfig } from "@playwright/test";

export default defineConfig({
  outputDir: "test-results",
  // One running copy of the app: two tests at once would open each other's window.
  workers: 1,
  projects: [
    { name: "e2e", testDir: "tests/e2e", use: { channel: "msedge" } },
    { name: "window", testDir: "tests/window", timeout: 120_000 },
  ],
});
