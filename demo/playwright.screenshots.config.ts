import { defineConfig } from "@playwright/test";

function viewportProject(name: string, width: number, height: number) {
  return {
    name,
    outputDir: `./build/screenshots/${width}x${height}`,
    use: { viewport: { width, height } },
  };
}

export default defineConfig({
  testDir: "./e2e",
  testMatch: "screenshots.ts",
  timeout: 180_000,
  use: {
    baseURL: process.env.PLAYWRIGHT_BASE_URL ?? "http://127.0.0.1:8080",
    channel: "chromium",
    colorScheme: "light",
    contextOptions: { reducedMotion: "reduce" },
  },
  projects: [
    viewportProject("mobile", 390, 844),
    viewportProject("tablet", 768, 1024),
    viewportProject("desktop", 1440, 900),
  ],
});
