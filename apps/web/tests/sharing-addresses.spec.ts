import { expect } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import jsQR from "jsqr";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

const first = "http://192.168.1.20:5050";
const second = "http://10.0.0.8:5050";

async function decode(page: import("@playwright/test").Page, address: string) {
  const matrix = await page.locator(".host-primary-address").getByRole("img", { name: "QR code for " + address, exact: true }).evaluate(svg => ({
    size: Number(svg.getAttribute("data-qr-size")), path: svg.querySelector("path")!.getAttribute("d")!,
  }));
  const scale = 8, width = matrix.size * scale;
  const pixels = new Uint8ClampedArray(width * width * 4).fill(255);
  for (const match of matrix.path.matchAll(/M([0-9]+) ([0-9]+)h1v1h-1z/g)) {
    for (let y = Number(match[2]) * scale; y < (Number(match[2]) + 1) * scale; y++)
      for (let x = Number(match[1]) * scale; x < (Number(match[1]) + 1) * scale; x++) {
        const i = (y * width + x) * 4; pixels[i] = pixels[i + 1] = pixels[i + 2] = 0;
      }
  }
  expect(jsQR(pixels, width, width)?.data).toBe(address);
}

test("collapsed networks switch the primary QR, retain keyboard focus and forget removed addresses", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  boundary.state.addresses = [first, second, first, "http://127.0.0.2:5050", "http://0.0.0.0:5050"];
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  const summary = page.locator(".host-network-details summary");
  await expect(summary).toHaveText("Network addresses (2)");
  const choose = page.getByRole("button", { name: "Set " + second + " as primary address", exact: true });
  await expect(choose).toBeHidden();
  await summary.focus(); await page.keyboard.press("Enter");
  await choose.focus(); await page.keyboard.press("Enter");
  await expect(choose).toBeFocused();
  await expect(choose).toHaveAttribute("aria-pressed", "true");
  await decode(page, second);
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await page.getByRole("button", { name: "简体中文", exact: true }).click();
  await page.getByRole("button", { name: "关闭", exact: true }).click();
  await expect(page.locator(".host-copy-feedback")).toHaveText("主地址已切换为 " + second);
  await expect(page.getByRole("img", { name: second + " 的二维码", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "设置", exact: true }).click();
  await page.getByRole("button", { name: "English", exact: true }).click();
  await page.getByRole("button", { name: "Close", exact: true }).click();
  const calls = boundary.calls.length;
  boundary.state.addresses = [first, second];
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect.poll(() => boundary.calls.length).toBeGreaterThan(calls);
  await decode(page, second);
  boundary.state.addresses = [first];
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await decode(page, first);
  boundary.state.addresses = [second, first];
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(summary).toBeVisible();
  await decode(page, first);
  await page.getByRole("button", { name: "Stop sharing", exact: true }).click();
  await expect(page.getByRole("img", { name: /QR code/ })).toHaveCount(0);
});

test("enlarged QR supports Escape and returns focus without restarting the service", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  const enlarge = page.getByRole("button", { name: "Enlarge QR code" });
  await enlarge.click();
  const dialog = page.getByRole("dialog", { name: "Scan to connect" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("img", { name: "QR code for " + first, exact: true })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(enlarge).toBeFocused();
  expect(boundary.calls.filter(call => call.command === "start_service")).toHaveLength(1);
});

for (const width of [320, 390, 1440]) {
  test(`scan panel remains prominent with many addresses at ${width}px`, async ({ page, service }) => {
    const boundary = await installNativeBoundary(page, service.url, { privateStorage: true });
    await page.setViewportSize({ width, height: 900 });
    await page.goto("http://tauri.localhost");
    await page.getByRole("button", { name: "Start sharing", exact: true }).click();
    boundary.state.addresses = [first, ...Array.from({ length: 15 }, (_, n) => `http://10.0.${n}.123:5050`)];
    await page.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect(page.locator(".host-network-details summary")).toHaveText("Network addresses (16)");
    const qr = page.locator(".host-primary-address .host-qr svg");
    const box = (await qr.boundingBox())!;
    expect(box.y + box.height).toBeLessThan(900);
    expect(box.width).toBeGreaterThanOrEqual(180);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    if (process.env.INOUT_VISUAL_REVIEW_DIR) {
      mkdirSync(process.env.INOUT_VISUAL_REVIEW_DIR, { recursive: true });
      await page.screenshot({ path: join(process.env.INOUT_VISUAL_REVIEW_DIR, `sharing-${width}.png`), fullPage: true });
    }
    await page.locator(".host-network-details summary").click();
    await expect(page.locator(".host-network-list li")).toHaveCount(16);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  });
}

test("reduced motion disables startup and disclosure animations", async ({ page, service }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const boundary = await installNativeBoundary(page, service.url, { privateStorage: true, holdInitialStatus: true });
  await page.goto("http://tauri.localhost");
  await expect(page.locator(".startup-signal")).toBeVisible();
  expect(await page.locator(".startup-screen").evaluate(element => element.getAnimations({ subtree: true }).length)).toBe(0);
  boundary.releaseInitialStatus();
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  boundary.state.addresses = [first, second];
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await page.locator(".host-network-details summary").click();
  expect(await page.locator(".host-network-details").evaluate(element => element.getAnimations({ subtree: true }).length)).toBe(0);
});
