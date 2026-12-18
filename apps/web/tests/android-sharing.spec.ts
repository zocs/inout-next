import { expect } from "@playwright/test";
import jsQR from "jsqr";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

test("foreground-only private hosts offer scan addresses without an unsupported local browser action", async ({ page, service }) => {
  await installNativeBoundary(page, service.url, { privateStorage: true, backgroundSharing: false });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  await expect(page.getByRole("img", { name: "QR code for http://192.168.1.20:5050", exact: true })).toBeVisible();
  await expect(page.getByRole("link", { name: /Open http/ })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Copy address http://192.168.1.20:5050", exact: true })).toBeVisible();
  await expect(page.getByText("This device", { exact: true })).toHaveCount(0);
});

test("mobile settings use compact styled controls and preserve the sharing draft", async ({ page, service }) => {
  await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.setViewportSize({ width: 320, height: 740 });
  await page.goto("http://tauri.localhost");
  await page.getByLabel("Port", { exact: true }).fill("5055");
  const settings = page.getByRole("button", { name: "Settings", exact: true });
  const header = page.locator(".app-header");
  expect((await header.boundingBox())!.height).toBeLessThanOrEqual(90);
  expect((await settings.boundingBox())!.width).toBe(48);
  await settings.click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.locator("select")).toHaveCount(0);
  await dialog.getByRole("button", { name: "简体中文", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-Hans");
  await dialog.getByRole("button", { name: "莓紫", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "berry");
  await expect(dialog.getByRole("button", { name: "莓紫", exact: true })).toHaveAttribute("aria-pressed", "true");
  await dialog.getByRole("button", { name: "关闭", exact: true }).click();
  await expect(page.getByLabel("端口", { exact: true })).toHaveValue("5055");
  await expect(page.getByRole("button", { name: "设置", exact: true })).toBeFocused();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

test("sharing addresses open and copy through native controls and the QR decodes to the address alone", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("http://tauri.localhost");
  await page.getByRole("textbox", { name: "Access key", exact: true }).fill("private-key-never-in-QR");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  const address = "http://192.168.1.20:5050";
  await page.getByRole("button", { name: "Copy address " + address, exact: true }).click();
  await expect(page.getByRole("status").filter({ hasText: "Address copied" })).toBeVisible();
  await page.getByRole("link", { name: "Open " + address, exact: true }).click();
  expect(boundary.calls.some(call => call.command === "copy_address" && JSON.stringify(call.args) === JSON.stringify({ address }))).toBe(true);
  expect(boundary.calls.some(call => call.command === "open_address" && JSON.stringify(call.args) === JSON.stringify({ address }))).toBe(true);
  const bitmap = await page.getByRole("img", { name: "QR code for " + address, exact: true }).evaluate(element => {
    const source = element as HTMLCanvasElement;
    const sample = document.createElement("canvas");
    sample.width = sample.height = Number(source.dataset.qrSize) * 8;
    const context = sample.getContext("2d")!;
    context.imageSmoothingEnabled = false;
    context.drawImage(source, 0, 0, sample.width, sample.height);
    return { width: sample.width, pixels: Array.from(context.getImageData(0, 0, sample.width, sample.height).data) };
  });
  expect(jsQR(new Uint8ClampedArray(bitmap.pixels), bitmap.width, bitmap.width)?.data).toBe(address);
  await page.getByRole("button", { name: "Stop sharing", exact: true }).click();
  await expect(page.getByRole("img")).toHaveCount(0);
  await expect(page.getByRole("link", { name: "Open " + address, exact: true })).toHaveCount(0);
});

test("QR bitmap is reused across copy feedback, theme and language changes", async ({ page, service }) => {
  await page.addInitScript(() => {
    const metrics = window as unknown as { qrDrawCalls: number };
    metrics.qrDrawCalls = 0;
    const fill = CanvasRenderingContext2D.prototype.fillRect;
    CanvasRenderingContext2D.prototype.fillRect = function(x, y, width, height) {
      if (this.canvas.closest(".host-qr")) metrics.qrDrawCalls++;
      return fill.call(this, x, y, width, height);
    };
  });
  await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  await expect(page.locator(".host-qr canvas")).toBeVisible();
  const count = () => page.evaluate(() => (window as unknown as { qrDrawCalls: number }).qrDrawCalls);
  const draws = await count();
  expect(draws).toBeGreaterThan(0);
  await page.getByRole("button", { name: "Copy address http://192.168.1.20:5050", exact: true }).click();
  await expect(page.getByText("Address copied", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await page.getByRole("button", { name: "Ocean", exact: true }).click();
  await page.getByRole("button", { name: "简体中文", exact: true }).click();
  await page.getByRole("button", { name: "关闭", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-Hans");
  expect(await count()).toBe(draws);
});

test("QR retains vector fallback when the bitmap context is unavailable", async ({ page, service }) => {
  await page.addInitScript(() => Object.defineProperty(HTMLCanvasElement.prototype, "getContext", { value: () => null }));
  await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  const address = "http://192.168.1.20:5050";
  const image = page.getByRole("img", { name: "QR code for " + address, exact: true });
  await expect(image).toBeVisible();
  const matrix = await image.evaluate(svg => ({ size: Number(svg.getAttribute("data-qr-size")), path: svg.querySelector("path")!.getAttribute("d")! }));
  const width = matrix.size * 8, pixels = new Uint8ClampedArray(width * width * 4).fill(255);
  for (const match of matrix.path.matchAll(/M([0-9]+) ([0-9]+)h1v1h-1z/g)) {
    const left = Number(match[1]) * 8, top = Number(match[2]) * 8;
    for (let y = top; y < top + 8; y++) for (let x = left; x < left + 8; x++) {
      const i = (y * width + x) * 4; pixels[i] = pixels[i + 1] = pixels[i + 2] = 0;
    }
  }
  expect(jsQR(pixels, width, width)?.data).toBe(address);
});
