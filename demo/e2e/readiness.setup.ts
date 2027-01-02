import { expect, test, waitForHydration } from "./fixtures";

test("application starts and hydrates", async ({ page }) => {
  let resume!: () => void;
  const paused = new Promise<void>((resolve) => { resume = resolve; });
  await page.route(/\.wasm(?:\?|$)/, async (route) => {
    await paused;
    await route.continue();
  });
  const splash = page.locator("#splash");
  try {
    const response = await page.goto("/", { waitUntil: "commit" });
    expect(response?.status()).toBe(200);
    expect(await response?.text()).toContain("<title>Randomness explorer · drand-rs</title>");
    await expect(splash).toHaveText("Loading...");
    await expect(splash).toBeVisible();
    await expect(splash).toHaveCSS("position", "fixed");
  } finally {
    resume();
  }
  await waitForHydration(page, 60_000);
  await expect(splash).toBeHidden();
  await expect(page.locator('link[rel="stylesheet"][href*="/style-"]')).toHaveCount(1);
});
