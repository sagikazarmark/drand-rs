import { defineConfig, devices } from "@playwright/test";

const production = process.env.DEMO_PRODUCTION === "1";
const port = process.env.PLAYWRIGHT_PORT ?? "18189";
const baseURL = production
  ? `http://127.0.0.1:${port}`
  : process.env.PLAYWRIGHT_BASE_URL ?? "http://127.0.0.1:8080";

export default defineConfig({
  globalSetup: production ? undefined : "./e2e/readiness.ts",
  webServer: production
    ? {
        command: "caddy run --config playwright.Caddyfile --adapter caddyfile",
        env: { PLAYWRIGHT_PORT: port },
        url: baseURL,
      }
    : undefined,
  testDir: "./e2e",
  outputDir: "./build/playwright/test-results",
  fullyParallel: false,
  forbidOnly: !!process.env.CI,
  retries: 0,
  workers: 1,
  timeout: 30_000,
  expect: {
    timeout: 10_000,
  },
  reporter: [
    ["line"],
    ["html", { open: "never", outputFolder: "./build/playwright/report" }],
  ],
  use: {
    ...devices["Desktop Chrome"],
    baseURL,
    channel: "chromium",
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
    video: "retain-on-failure",
  },
  projects: [
    {
      name: "readiness",
      testMatch: /readiness\.setup\.ts/,
      timeout: 600_000,
    },
    {
      name: "web",
      testMatch: /.*\.spec\.ts/,
      dependencies: ["readiness"],
    },
  ],
});
