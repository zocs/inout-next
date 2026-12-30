import { expect } from "@playwright/test";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

for (const privateStorage of [false, true]) {
  test("native layout keeps the setup and scan actions readable at desktop and phone widths " + privateStorage, async ({ page, service }) => {
    await installNativeBoundary(page, service.url, { privateStorage });
    await page.goto("http://tauri.localhost");
    if (!privateStorage) await page.getByRole("button", { name: "Choose folder", exact: true }).click();
    for (const width of [320, 390, 760, 900, 1060, 1440]) {
      await page.setViewportSize({ width, height: 900 });
      await page.evaluate(() => window.scrollTo(0, 0));
      await expect(page.locator(".host-connection")).toBeHidden();
      const start = page.getByRole("button", { name: "Start sharing", exact: true });
      await expect(start).toBeVisible();
      expect((await start.boundingBox())!.y + (await start.boundingBox())!.height).toBeLessThan(900);
      expect(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth)).toBe(false);
    }
    await page.getByRole("button", { name: "Start sharing", exact: true }).click();
    await expect(page.locator(".host-access-details")).not.toHaveAttribute("open");
    for (const width of [320, 390, 760, 900, 1060, 1440]) {
      await page.setViewportSize({ width, height: 900 });
      await page.evaluate(() => window.scrollTo(0, 0));
      const qr = page.locator(".host-primary-address .host-qr svg");
      await expect(qr).toBeVisible();
      const box = (await qr.boundingBox())!;
      expect(box.width).toBeGreaterThanOrEqual(180);
      expect(box.y + box.height).toBeLessThan(900);
      expect(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth)).toBe(false);
      await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeEnabled();
    }
  });
}
