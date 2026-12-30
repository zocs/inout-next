import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect } from "@playwright/test";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

test("first launch presents Downloads and system shortcuts, with settings preserving the draft", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { initialDownloads: true });
  await page.goto("http://tauri.localhost");
  await expect(page.getByText("/users/example/Downloads", { exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: "Start sharing", exact: true })).toBeEnabled();
  await page.getByRole("button", { name: "Pictures", exact: true }).click();
  await expect(page.getByText("/users/example/Pictures", { exact: true })).toBeVisible();
  await page.getByLabel("Allow uploads", { exact: true }).check();
  await page.getByLabel("Port", { exact: true }).fill("5057");
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await expect(page.getByRole("button", { name: "Start sharing", exact: true })).toBeHidden();
  await page.getByLabel("Keep sharing when the window closes", { exact: true }).check();
  await page.getByRole("button", { name: "简体中文", exact: true }).click();
  await expect(page.getByText("也许是更友好的可控文件传输工具", { exact: true })).toBeVisible();
  if (process.env.INOUT_VISUAL_REVIEW_DIR) { mkdirSync(process.env.INOUT_VISUAL_REVIEW_DIR, {recursive:true}); await page.screenshot({path:join(process.env.INOUT_VISUAL_REVIEW_DIR,"desktop-settings-zh.png"),fullPage:true}); }
  await page.getByRole("button", { name: "关闭", exact: true }).click();
  await expect(page.getByLabel("允许上传", { exact: true })).toBeChecked();
  await expect(page.getByLabel("端口", { exact: true })).toHaveValue("5057");
  expect(boundary.calls.some(call => call.command === "select_common_folder" && JSON.stringify(call.args) === '{"id":"pictures"}')).toBe(true);
  expect(boundary.calls.some(call => call.command === "set_background_mode" && JSON.stringify(call.args) === '{"enabled":true}')).toBe(true);
});

test("each secondary address opens its own QR without changing the primary address", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { initialDownloads: true });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  const primary = "http://192.168.1.20:7100", secondary = "http://10.0.0.8:7100";
  boundary.state.addresses = [primary, secondary];
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await page.locator(".host-network-details summary").click();
  const trigger = page.getByRole("button", { name: "Show QR code for " + secondary, exact: true });
  await trigger.focus(); await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog").getByRole("img", { name: "QR code for " + secondary, exact: true })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(trigger).toBeFocused();
  await expect(page.locator(".host-primary-address").getByRole("img", { name: "QR code for " + primary, exact: true })).toBeVisible();
});

test("host observations display access and transfer results and survive stopping", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { initialDownloads: true });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  boundary.activity.access.push({ id: 1, time_ms: Date.now(), peer: "192.168.1.30", method: "GET", route: "/api/v1/entries", status: 200 });
  boundary.activity.transfers.records.push({ id: 1, kind: "upload", path: "holiday.mp4", bytes: 3_221_225_472, total: 3_221_225_472, state: "published", started_ms: Date.now() });
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(page.getByText("holiday.mp4", { exact: true })).toBeVisible();
  await expect(page.getByText("Saved", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Access (1)", exact: true }).click();
  await expect(page.getByText("192.168.1.30", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Stop sharing", exact: true }).click();
  await expect(page.getByText("192.168.1.30", { exact: true })).toBeVisible();
});
