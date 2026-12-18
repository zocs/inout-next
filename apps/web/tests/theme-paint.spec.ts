import { expect } from "@playwright/test";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

test("theme palettes paint atomically and restore normal transitions after rapid choices", async ({ page, service }) => {
  await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.goto("http://tauri.localhost");
  await page.getByLabel("Port", { exact: true }).fill("5058");
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  const paused = new Date("2030-01-01T00:00:00Z");
  await page.clock.install({ time: paused });
  await page.clock.pauseAt(paused);
  const action = page.locator(".form-actions .button");
  await page.getByRole("button", { name: "Tangerine", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "tangerine");
  await expect(page.locator("html")).toHaveAttribute("data-theme-switching", "");
  expect(await action.evaluate(el => getComputedStyle(el).transitionDuration)).toBe("0s");
  await page.getByRole("button", { name: "Ocean", exact: true }).click();
  await page.clock.runFor(80);
  await expect(page.locator("html")).toHaveAttribute("data-theme", "ocean");
  await expect(page.locator("html")).not.toHaveAttribute("data-theme-switching");
  expect(await action.evaluate(el => getComputedStyle(el).transitionDuration)).toBe("0.16s");
  await page.getByRole("button", { name: "Ocean", exact: true }).click();
  await expect(page.locator("html")).not.toHaveAttribute("data-theme-switching");
  await page.getByRole("button", { name: "Close", exact: true }).click();
  await expect(page.getByLabel("Port", { exact: true })).toHaveValue("5058");
  expect(await page.evaluate(() => localStorage.getItem("share-ui.theme"))).toBe("ocean");
});
