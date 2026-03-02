import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "test/e2e",
  projects: [{ name: "chromium", use: { browserName: "chromium" } }],
  webServer: {
    command: "npx serve -l 3033 --no-clipboard .",
    port: 3033,
    reuseExistingServer: !process.env.CI,
  },
});
