import { chained, due, expect, historical, live, mainnet, quicknet, test, waitForHydration } from "./fixtures";

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await waitForHydration(page);
});

test("look up a round, check the pinned value and resume live updates", async ({ page }) => {
  const input = page.getByLabel("Round number");
  await input.fill(String(live.round + 1));
  await input.press("Enter");
  await expect(page.getByRole("alert")).toContainText("hasn’t been published");
  await input.fill(String(historical.round));
  await page.getByRole("button", { name: "Look up" }).click();
  await expect(page.locator(".digest code")).toHaveText(historical.randomness);
  await expect(page.getByLabel("BLS signature")).toHaveValue(historical.signature);
  await page.getByRole("button", { name: "Go live" }).click();
  await expect(page.locator(".digest code")).toHaveText(live.randomness);
  await expect(page.getByText("Next round in", { exact: false })).toBeVisible();
});

test("the live feed catches up after the browser clock advances", async ({ page }) => {
  await page.getByRole("button", { name: "Pause live" }).click();
  await page.clock.setFixedTime(due(quicknet, historical.round));
  await page.getByRole("button", { name: "Go live" }).click();
  await expect(page.getByLabel("BLS signature")).toHaveValue(historical.signature);
  await page.clock.setFixedTime(due(quicknet, live.round));
  await expect(page.locator(".digest code")).toHaveText(live.randomness);
  await expect(page.getByLabel("BLS signature")).toHaveValue(live.signature);
});

test("editing pins the round; reset restores the verified signature", async ({ page }) => {
  const signature = page.getByLabel("BLS signature");
  const verify = page.getByRole("button", { name: "Verify signature" });
  await signature.fill(historical.signature);
  await expect(page.getByText("Fixed round")).toBeVisible();
  await verify.click();
  await expect(page.getByText(/Verification failed/)).toBeVisible();
  await expect(page.locator(".digest code")).toHaveText(live.randomness);
  await page.getByRole("button", { name: "Reset" }).click();
  await expect(signature).toHaveValue(live.signature);
  await verify.click();
  await expect(page.getByText(`Valid signature for round #${live.round}.`)).toBeVisible();
});

test("switching to Default verifies a chained beacon", async ({ page }) => {
  await page.getByRole("button", { name: "Pause live" }).click();
  await page.clock.setFixedTime(due(mainnet, chained.round));
  await page.getByLabel("Network").selectOption("default");
  await expect(page.locator(".digest code")).toHaveText(chained.randomness);
  await page.getByText("Previous signature").click();
  await expect(page.getByText(chained.previous_signature)).toBeVisible();
  await page.getByRole("button", { name: "Verify signature" }).click();
  await expect(page.getByText(`Valid signature for round #${chained.round}.`)).toBeVisible();
});

test("the source and verified randomness are copyable", async ({ page, context, browserName }) => {
  test.skip(browserName !== "chromium", "Granting clipboard-read/write requires Chromium.");
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const clipboard = () => page.evaluate(() => navigator.clipboard.readText());
  await page.getByRole("button", { name: "Copy randomness" }).click();
  await expect.poll(clipboard).toBe(live.randomness);
  await page.getByRole("button", { name: "Rust examples" }).click();
  await page.getByRole("button", { name: "Copy fetch example" }).click();
  await expect.poll(clipboard).toContain("client.wait_for(round");
});
