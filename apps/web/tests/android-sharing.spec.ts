import { expect } from "@playwright/test";
import jsQR from "jsqr";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

test("foreground-only private hosts offer scan addresses without an unsupported local browser action", async ({ page, service }) => {
  await installNativeBoundary(page, service.url, { privateStorage: true, backgroundSharing: false });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  await expect(page.getByRole("img", { name: "QR code for http://192.168.1.20:7100", exact: true })).toBeVisible();
  await expect(page.getByRole("link", { name: /Open http/ })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Copy address http://192.168.1.20:7100", exact: true })).toBeVisible();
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
  expect((await settings.boundingBox())!.height).toBeGreaterThanOrEqual(48);
  await settings.click();
  const dialog = page.locator(".host-settings-page");
  await expect(dialog.locator("select")).toHaveCount(0);
  await dialog.getByRole("button", { name: "简体中文", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-Hans");
  await dialog.getByRole("button", { name: "莓紫", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "berry");
  await expect(dialog.getByRole("button", { name: "莓紫", exact: true })).toHaveAttribute("aria-pressed", "true");
  await dialog.getByRole("button", { name: "关闭", exact: true }).click();
  await expect(page.getByLabel("端口", { exact: true })).toHaveValue("5055");
  await expect(page.getByRole("button", { name: "设置", exact: true })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

test("sharing addresses open and copy through native controls and the QR decodes to the address alone", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("http://tauri.localhost");
  await page.getByRole("textbox", { name: "Access key", exact: true }).fill("private-key-never-in-QR");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  const address = "http://192.168.1.20:7100";
  await page.getByRole("button", { name: "Copy address " + address, exact: true }).click();
  await expect(page.getByRole("status").filter({ hasText: "Address copied" })).toBeVisible();
  await page.getByRole("link", { name: "Open " + address, exact: true }).click();
  expect(boundary.calls.some(call => call.command === "copy_address" && JSON.stringify(call.args) === JSON.stringify({ address }))).toBe(true);
  expect(boundary.calls.some(call => call.command === "open_address" && JSON.stringify(call.args) === JSON.stringify({ address }))).toBe(true);
  const matrix = await page.getByRole("img", { name: "QR code for " + address, exact: true }).evaluate(svg => ({
    size: Number(svg.getAttribute("data-qr-size")), path: svg.querySelector("path")!.getAttribute("d")!,
  }));
  const scale = 8, width = matrix.size * scale;
  const pixels = new Uint8ClampedArray(width * width * 4).fill(255);
  for (const match of matrix.path.matchAll(/M([0-9]+) ([0-9]+)h1v1h-1z/g)) {
    const left = Number(match[1]) * scale, top = Number(match[2]) * scale;
    for (let y = top; y < top + scale; y++) for (let x = left; x < left + scale; x++) {
      const i = (y * width + x) * 4; pixels[i] = pixels[i + 1] = pixels[i + 2] = 0;
    }
  }
  expect(jsQR(pixels, width, width)?.data).toBe(address);
  await page.getByRole("button", { name: "Stop sharing", exact: true }).click();
  await expect(page.getByRole("img")).toHaveCount(0);
  await expect(page.getByRole("link", { name: "Open " + address, exact: true })).toHaveCount(0);
});
