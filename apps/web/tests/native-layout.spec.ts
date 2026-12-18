import { expect } from "@playwright/test";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

for (const privateStorage of [false, true]) {
  test("native " + (privateStorage ? "private storage" : "folder") + " layout follows connection reading order and viewport", async ({ page, service }) => {
    await installNativeBoundary(page, service.url, { privateStorage });
    await page.goto("http://tauri.localhost");
    if (!privateStorage) await page.getByRole("button", { name: "Choose folder", exact: true }).click();
    await expect(page.getByLabel("Port", { exact: true })).toHaveValue("5050");
    if (privateStorage) await expect(page.getByLabel("Share on the local network", { exact: true })).toHaveCount(0);
    if (privateStorage) {
      await page.getByRole("button", { name: "Settings", exact: true }).click();
      await expect(page.getByRole("button", { name: "Slate", exact: true })).toBeVisible();
      await page.getByRole("button", { name: "Close", exact: true }).click();
    } else await expect(page.getByRole("option", { name: "Slate", exact: true })).toHaveCount(1);
    for (const width of [320, 390, 760, 900, 901, 1060, 1440]) {
      await page.setViewportSize({ width, height: 760 });
      await page.evaluate(() => window.scrollTo(0, 0));
      const layout = await page.evaluate(() => {
        const connection = document.querySelector(".host-connection")!;
        const settings = document.querySelector(".host-settings")!;
        const panel = connection.getBoundingClientRect(), form = settings.getBoundingClientRect();
        const access = settings.querySelector("fieldset")!.getBoundingClientRect();
        const key = settings.querySelector('[aria-labelledby="host-key-title"]')!.getBoundingClientRect();
        return {
          ordered: !!(connection.compareDocumentPosition(settings) & Node.DOCUMENT_POSITION_FOLLOWING),
          overflow: document.documentElement.scrollWidth > innerWidth,
          connection: { left: panel.left, right: panel.right, top: panel.top, bottom: panel.bottom },
          settings: { left: form.left, right: form.right, top: form.top },
          access: { right: access.right, top: access.top }, key: { left: key.left, top: key.top },
        };
      });
      expect(layout.ordered).toBe(true);
      expect(layout.overflow).toBe(false);
      expect(layout.connection.left).toBeGreaterThanOrEqual(0);
      expect(layout.connection.right).toBeLessThanOrEqual(width);
      expect(layout.settings.right).toBeLessThanOrEqual(width);
      if (width <= 900) expect(layout.connection.bottom).toBeLessThanOrEqual(layout.settings.top);
      else expect(layout.connection.left).toBeGreaterThan(layout.settings.right);
      if (width >= 1000) {
        expect(layout.key.left).toBeGreaterThan(layout.access.right);
        expect(Math.abs(layout.key.top - layout.access.top)).toBeLessThanOrEqual(1);
      }
      const start = page.getByRole("button", { name: "Start sharing", exact: true });
      await start.scrollIntoViewIfNeeded();
      const action = await start.boundingBox();
      expect(action).not.toBeNull();
      expect(action!.y).toBeGreaterThanOrEqual(0);
      expect(action!.y + action!.height).toBeLessThanOrEqual(760);
      expect(action!.height).toBeGreaterThanOrEqual(privateStorage ? 48 : 40);
      if (privateStorage) {
        expect(action!.width).toBeLessThan(220);
        expect(action!.width).toBeLessThan(layout.settings.right - layout.settings.left);
      }
    }
  });
}
