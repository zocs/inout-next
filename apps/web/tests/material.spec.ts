import { expect } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

test("sharing guidance is discoverable with a keyboard and keeps the draft and primary action", async ({ page, service }) => {
  await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.goto("http://tauri.localhost");
  await page.getByLabel("Port", { exact: true }).fill("5059");
  const guidance = page.getByText("Files uploaded here stay in this app. Uninstalling removes them.", { exact: true });
  await expect(guidance).toBeHidden();
  const summary = page.locator(".sharing-help summary");
  await summary.focus(); await page.keyboard.press("Enter");
  await expect(guidance).toBeVisible();
  await expect(page.getByText("Optional for uploads and file management. Deleting files requires an access key.", { exact: true })).toBeVisible();
  await page.keyboard.press("Enter");
  await expect(guidance).toBeHidden();
  await expect(summary).toBeFocused();
  await expect(page.getByLabel("Port", { exact: true })).toHaveValue("5059");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  await expect(page.getByRole("img", { name: "QR code for http://192.168.1.20:5059", exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeFocused();
});

test("foreground limitation stays visible while detailed recovery guidance is folded", async ({ page, service }) => {
  await installNativeBoundary(page, service.url, { privateStorage: true, backgroundSharing: false });
  await page.goto("http://tauri.localhost");
  await expect(page.getByRole("note")).toHaveText("Keep this app open while sharing.");
  const detailed = page.getByText("Keep this app on screen. Sharing stops when it goes into the background. Return here and start sharing again.", { exact: true });
  await expect(detailed).toBeHidden();
  await page.locator(".sharing-help summary").click();
  await expect(detailed).toBeVisible();
});

for (const privateStorage of [false, true]) for (const width of [320, 390, 1440]) {
  test(`frosted ${privateStorage ? "mobile" : "desktop"} host preserves scan hierarchy at ${width}px`, async ({ page, service }) => {
    await installNativeBoundary(page, service.url, { privateStorage });
    await page.setViewportSize({ width, height: 900 });
    await page.goto("http://tauri.localhost");
    if (!privateStorage) {
      await page.getByRole("button", { name: "Choose folder", exact: true }).click();
      await page.getByLabel("Share on the local network", { exact: true }).check();
    }
    const visibleParagraphs = await page.locator(".host-main p").evaluateAll(elements => elements.filter(element => element.checkVisibility() && getComputedStyle(element).position !== "absolute").length);
    expect(visibleParagraphs).toBeLessThanOrEqual(3);
    await page.getByRole("button", { name: "Start sharing", exact: true }).click();
    const qr = page.locator(".host-primary-address .host-qr svg");
    await expect(qr).toBeVisible();
    expect((await qr.boundingBox())!.y + (await qr.boundingBox())!.height).toBeLessThan(900);
    expect(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth)).toBe(false);
    const material = await page.locator(".host-connection").evaluate(element => ({background:getComputedStyle(element).backgroundColor,blur:getComputedStyle(element).backdropFilter}));
    expect(material.blur).toBe("none");
    if (process.env.INOUT_VISUAL_REVIEW_DIR) {
      mkdirSync(process.env.INOUT_VISUAL_REVIEW_DIR, { recursive: true });
      await page.screenshot({ path: join(process.env.INOUT_VISUAL_REVIEW_DIR, `material-${privateStorage ? "mobile" : "desktop"}-${width}.png`), fullPage: true });
    }
    await page.emulateMedia({ contrast: "more", reducedMotion: "reduce" });
    await expect(page.locator(".host-connection")).toHaveCSS("background-color", "rgb(255, 255, 255)");
    await expect(page.locator(".app-header")).toHaveCSS("backdrop-filter", "none");
    await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeEnabled();
  });
}
