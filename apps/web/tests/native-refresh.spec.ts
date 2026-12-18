import { expect } from "@playwright/test";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

test("unchanged native status produces no React commits while changed settings reconcile", async ({ page, service }) => {
  await page.addInitScript(() => {
    let commits = 0;
    Object.assign(window, { nativeReactCommits: () => commits, __REACT_DEVTOOLS_GLOBAL_HOOK__: {
      supportsFiber: true, inject: () => 1, onCommitFiberRoot: () => { commits++; },
      onCommitFiberUnmount: () => {},
    } });
  });
  const boundary = await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeFocused();
  await expect(page.locator(".startup-screen")).toHaveCount(0);
  const commits = () => page.evaluate(() => (window as unknown as { nativeReactCommits: () => number }).nativeReactCommits());
  const initial = await commits();
  expect(initial).toBeGreaterThan(0);
  for (let i = 0; i < 3; i++) {
    const delivered = await page.evaluate(() => (window as unknown as { fixtureDeliveredReplies: string[] }).fixtureDeliveredReplies.filter(command => command === "host_status").length);
    await page.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect.poll(() => page.evaluate(() => (window as unknown as { fixtureDeliveredReplies: string[] }).fixtureDeliveredReplies.filter(command => command === "host_status").length)).toBeGreaterThan(delivered);
  }
  expect(await commits()).toBe(initial);
  boundary.state.activeSettings!.port = 5051;
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(page.getByLabel("Port", { exact: true })).toHaveValue("5051");
  expect(await commits()).toBeGreaterThan(initial);
});

test("native status refresh serializes slow replies and preserves immediate Start", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.goto("http://tauri.localhost");
  await expect(page.getByRole("button", { name: "Start sharing", exact: true })).toBeEnabled();
  await page.clock.install();
  boundary.holdHostStatus = true;
  const before = boundary.calls.filter(call => call.command === "host_status").length;
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect.poll(() => boundary.calls.filter(call => call.command === "host_status").length).toBe(before + 1);
  await page.evaluate(() => { for (let i = 0; i < 4; i++) window.dispatchEvent(new Event("focus")); });
  await page.clock.runFor(6_000);
  expect(boundary.calls.filter(call => call.command === "host_status")).toHaveLength(before + 1);
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeEnabled();
  // A refresh issued before Start cannot replace its newer session state.
  boundary.holdHostStatus = false;
  boundary.releaseHostStatus();
  await expect.poll(() => page.evaluate(() => (window as unknown as { fixtureDeliveredReplies: string[] }).fixtureDeliveredReplies.filter(command => command === "host_status").length)).toBe(before + 1);
  await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeEnabled();
});

test("hidden native page skips polling and immediately reconciles notification Stop on return", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { privateStorage: true });
  await page.goto("http://tauri.localhost");
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeEnabled();
  await page.clock.install();
  const before = boundary.calls.filter(call => call.command === "host_status").length;
  // Model platform visibility without a second foreground page or OS focus races.
  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", { configurable: true, value: "hidden" });
    document.dispatchEvent(new Event("visibilitychange"));
    window.dispatchEvent(new Event("focus"));
  });
  await page.clock.runFor(10_000);
  expect(boundary.calls.filter(call => call.command === "host_status")).toHaveLength(before);
  Object.assign(boundary.state, { running: false, managerUrl: null, addresses: [], activeSettings: null });
  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", { configurable: true, value: "visible" });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect(page.getByRole("button", { name: "Start sharing", exact: true })).toBeEnabled();
  expect(boundary.calls.filter(call => call.command === "host_status")).toHaveLength(before + 1);
});
