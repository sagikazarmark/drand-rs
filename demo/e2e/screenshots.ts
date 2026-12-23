import path from "node:path";
import { expect, test, waitForHydration } from "./fixtures";

test("capture the explorer and examples", async ({ page }, testInfo) => {
  await page.goto("/");
  await waitForHydration(page);
  await page.evaluate(() => document.fonts.ready);
  for (const name of ["explorer", "examples"]) {
    if (name === "examples") {
      await page.getByRole("button", { name: "Rust examples" }).click();
      await page.waitForFunction(() =>
        [...document.styleSheets].some((sheet) => sheet.href?.includes("github-light")),
      );
    }
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
      page.viewportSize()!.width,
    );
    await page.screenshot({
      path: path.join(testInfo.project.outputDir, `${name}.png`),
      animations: "disabled",
      fullPage: true,
    });
  }
});
