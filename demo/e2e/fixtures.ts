import { expect, test as base, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";

function fixture(name: string) {
  const url = new URL(`../../crates/drand/tests/data/${name}.json`, import.meta.url);
  return JSON.parse(readFileSync(url, "utf8"));
}

export const quicknet = fixture("info-quicknet-v2");
export const mainnet = fixture("info-default-v2");
export const live = fixture("quicknet-30000000-v1");
export const historical = fixture("quicknet-1000-v1");
export const chained = fixture("default-1000000-v1");

export function due(chain: typeof quicknet, round: number) {
  return new Date((chain.genesis_time + (round - 1) * chain.period) * 1000 + 500);
}

// Keep requests, round selection and BLS verification real. Only substitute the
// clock and the public relays, so CI can run without a live drand connection.
export const test = base.extend<{ relays: void }>({
  relays: [
    async ({ page }, use) => {
      const errors: Error[] = [];
      page.on("pageerror", (error) => errors.push(error));
      await page.clock.setFixedTime(due(quicknet, live.round));
      await page.route(/^https:\/\/(api[23]?\.drand\.sh|drand\.cloudflare\.com)\//, async (route) => {
        const url = route.request().url();
        const round = Number(url.split("/").pop());
        const fixtures = url.includes(quicknet.chain_hash) ? [live, historical] : [chained];
        const beacon = fixtures.find((b) => b.round === round);
        await route.fulfill({
          status: beacon ? 200 : 404,
          headers: { "Access-Control-Allow-Origin": "*" },
          json: beacon ?? {},
        });
      });
      await use();
      expect(errors).toEqual([]);
    },
    { auto: true },
  ],
});

export async function waitForHydration(page: Page, timeout = 10_000) {
  await expect(page.getByRole("heading", { name: `Round #${live.round}` })).toBeVisible({ timeout });
}

export { expect };
