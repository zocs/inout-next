import { nativeSettings } from "./native-settings";
import { expect } from "@playwright/test";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

test.describe("native host entry", () => {
  test.use({ serviceOptions: { writable: false, modules: "files" } });

  test("native controls use the folder dialog and explicit service options", async ({ page, service }) => {
    // The operating-system dialog and IPC are unavailable in Chromium. Keep the
    // exported app and asset server real, and replace only that native boundary.
    await page.addInitScript(({ managerUrl }) => {
      const state = { root: null as string | null, running: false, managerUrl: null as string | null, addresses: [] as string[],
        activeSettings: null as { network: boolean; port: number; uploads: boolean; manage: boolean; authRequired: boolean } | null };
      const calls: { command: string; args: unknown }[] = [];
      Object.assign(window, {
        nativeCalls: calls,
        __TAURI_INTERNALS__: {
          invoke: async (command: string, args?: { options?: unknown }) => {
            calls.push({ command, args });
            switch (command) {
              case "host_status": return { ...state };
              case "choose_folder":
                if (args && Object.keys(args).length) throw new Error("Folder selection accepts no path from JavaScript");
                state.root = "/folder-from-native-dialog"; return { ...state };
              case "create_access_key": return "fixture-native-key-64-characters-for-browser-interface-verification";
              case "start_service": {
                const options = args?.options as { network: boolean; port: number; uploads: boolean; manage: boolean; key: string | null };
                state.running = true; state.managerUrl = managerUrl; state.addresses = ["http://192.168.1.20:7100"];
                state.activeSettings = { network: options.network, port: options.port, uploads: options.uploads,
                  manage: options.manage, authRequired: options.key !== null };
                return { ...state };
              }
              case "stop_service": state.running = false; state.managerUrl = null; state.addresses = []; state.activeSettings = null; return { ...state };
              case "open_manager": return null;
              default: throw new Error("Unexpected native command: " + command);
            }
          },
        },
      });
    }, { managerUrl: service.url });
    await page.route("http://tauri.localhost/**", async (route) => {
      const original = new URL(route.request().url());
      const response = await route.fetch({ url: service.url + original.pathname + original.search });
      await route.fulfill({ response });
    });
    await page.goto("http://tauri.localhost");
    await expect(page.getByRole("heading", { name: "Share a folder", exact: true })).toBeVisible();
    await expect(page.getByRole("button", { name: "Start sharing", exact: true })).toBeDisabled();
    await page.getByRole("button", { name: "Choose folder", exact: true }).click();
    await expect(page.getByText("/folder-from-native-dialog", { exact: true })).toBeVisible();
    await page.getByLabel("Share on the local network", { exact: true }).check();
    await page.getByLabel("Allow uploads", { exact: true }).check();
    await page.getByLabel("Allow file management", { exact: true }).check();
    await expect(page.getByRole("button", { name: "Start sharing", exact: true })).toBeEnabled();
    await page.getByRole("button", { name: "Generate access key", exact: true }).click();
    await page.getByRole("button", { name: "Start sharing", exact: true }).click();
    await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeVisible();
    await expect(page.locator("button").filter({hasText:"Choose folder"})).toBeDisabled();
    const address = page.getByRole("link", { name: "Open http://192.168.1.20:7100", exact: true });
    await expect(address).toBeVisible();
    await expect(address).toHaveAttribute("href", "http://192.168.1.20:7100");
    await page.getByRole("button", { name: "Open file manager", exact: true }).click();
    const calls = await page.evaluate(() => (window as unknown as { nativeCalls: { command: string; args: unknown }[] }).nativeCalls);
    expect(calls.find((call) => call.command === "start_service")?.args).toEqual({ options: {
      network: true, port: 7100, uploads: true, manage: true,
      key: "fixture-native-key-64-characters-for-browser-interface-verification",
    } });
    expect(calls.filter((call) => call.command === "open_manager")).toHaveLength(1);
    await page.getByRole("button", { name: "Stop sharing", exact: true }).click();
    await expect(page.getByRole("button", { name: "Start sharing", exact: true })).toBeVisible();
    await expect(address).toHaveCount(0);
    await page.setViewportSize({ width: 390, height: 844 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  });

  test("loopback file manager stays a file manager when Tauri IPC is injected", async ({ page, service }) => {
    await page.addInitScript(() => {
      Object.assign(window, { __TAURI_INTERNALS__: { invoke: () => { throw new Error("The file webview must not use native controls"); } } });
    });
    await page.goto(service.url);
    await expect(page.getByRole("table", { name: "Shared files" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Choose folder", exact: true })).toHaveCount(0);
  });

  test("HTTP manager loads its own scripts without native host commands", async ({ page, service, request }) => {
    const scripts = new Set<string>();
    page.on("request", request => { if (request.resourceType() === "script") scripts.add(request.url()); });
    await page.goto(service.url);
    await expect(page.getByRole("table", { name: "Shared files", exact: true })).toBeVisible();
    expect(scripts.size).toBeGreaterThan(0);
    for (const script of scripts) {
      const response = await request.get(script);
      expect(response.ok()).toBe(true);
      expect(await response.text()).not.toContain("choose_folder");
    }
  });

  test("native chunk load failure releases startup and retry restores host controls", async ({ page, service }) => {
    await installNativeBoundary(page, service.url);
    let blocked = true;
    await page.route("**/native-host-*.js", route => blocked ? route.abort() : route.fallback());
    await page.goto("http://tauri.localhost");
    await expect(page.getByRole("heading", { name: "Cannot connect", exact: true })).toBeVisible();
    await expect(page.getByRole("button", { name: "Try again", exact: true })).toBeEnabled();
    await expect(page.locator(".startup-screen")).toHaveCount(0);
    blocked = false;
    await page.getByRole("button", { name: "Try again", exact: true }).click();
    await expect(page.getByRole("button", { name: "Choose folder", exact: true })).toBeEnabled();
  });

  test("pending passive status refresh coalesces timer and focus events", async ({ page, service }) => {
    const boundary = await installNativeBoundary(page, service.url, { holdInitialStatus: true });
    await page.clock.install();
    await page.goto("http://tauri.localhost");
    await expect.poll(() => boundary.calls.filter(call => call.command === "host_status").length).toBe(1);
    await page.evaluate(() => {
      window.dispatchEvent(new Event("focus"));
      window.dispatchEvent(new Event("focus"));
    });
    await page.clock.runFor(4_000);
    expect(boundary.calls.filter(call => call.command === "host_status")).toHaveLength(1);
    boundary.releaseInitialStatus();
    await expect(page.getByRole("button", { name: "Choose folder", exact: true })).toBeEnabled();
    await page.clock.runFor(2_000);
    await expect.poll(() => boundary.calls.filter(call => call.command === "host_status").length).toBe(2);
  });

  test("a pending passive reply does not block Stop or restore its old state", async ({ page, service }) => {
    const boundary = await installNativeBoundary(page, service.url);
    await page.clock.install();
    await page.goto("http://tauri.localhost");
    await page.getByRole("button", { name: "Choose folder", exact: true }).click();
    await page.getByRole("button", { name: "Start sharing", exact: true }).click();
    await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeEnabled();
    boundary.holdCompletedReplies.add("host_status");
    await page.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect.poll(() => boundary.completedReplyCount("host_status")).toBe(1);
    await page.getByRole("button", { name: "Stop sharing", exact: true }).click();
    await expect(page.getByRole("button", { name: "Start sharing", exact: true })).toBeEnabled();
    boundary.releaseCompletedReply("host_status");
    await expect.poll(() => page.evaluate(() => (window as unknown as { fixtureDeliveredReplies: string[] }).fixtureDeliveredReplies.filter(command => command === "host_status").length)).toBe(2);
    await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Start sharing", exact: true })).toBeEnabled();
  });

  test("renderer-free startup errors retain localization across language changes", async ({ page, service }) => {
    const boundary = await installNativeBoundary(page, service.url);
    await page.goto("http://tauri.localhost");
    await page.getByRole("button", { name: "Choose folder", exact: true }).click();
    boundary.commandErrors.set("start_service", "The selected folder is no longer available; choose another folder");
    await page.getByRole("button", { name: "Start sharing", exact: true }).click();
    await expect(page.getByRole("alert")).toContainText("The selected folder is no longer available");
    await nativeSettings(page, "zh-Hans");
    await expect(page.getByRole("alert")).toContainText("所选文件夹已不可用");
    await expect(page.getByRole("button", { name: "开始共享", exact: true })).toBeEnabled();
  });

  test("successful passive status clears its earlier connection error", async ({ page, service }) => {
    await installNativeBoundary(page, service.url, { initialStatusError: "Native status temporarily unavailable" });
    await page.clock.install();
    await page.goto("http://tauri.localhost");
    await expect(page.getByRole("alert")).toContainText("Native status temporarily unavailable");
    await page.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect(page.getByRole("button", { name: "Choose folder", exact: true })).toBeEnabled();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });

  test("successful passive status preserves an unrelated action error", async ({ page, service }) => {
    const boundary = await installNativeBoundary(page, service.url);
    await page.clock.install();
    await page.goto("http://tauri.localhost");
    await page.getByRole("button", { name: "Choose folder", exact: true }).click();
    await page.getByRole("button", { name: "Start sharing", exact: true }).click();
    boundary.commandErrors.set("open_manager", "The local manager could not open");
    await page.getByRole("button", { name: "Open file manager", exact: true }).click();
    await expect(page.getByRole("alert")).toContainText("The local manager could not open");
    const deliveredBefore = await page.evaluate(() => (window as unknown as { fixtureDeliveredReplies: string[] }).fixtureDeliveredReplies.filter(command => command === "host_status").length);
    await page.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect.poll(() => page.evaluate(() => (window as unknown as { fixtureDeliveredReplies: string[] }).fixtureDeliveredReplies.filter(command => command === "host_status").length)).toBe(deliveredBefore + 1);
    await expect(page.getByRole("alert")).toContainText("The local manager could not open");
    boundary.commandErrors.set("host_status", "Native status temporarily unavailable");
    await page.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect.poll(() => page.evaluate(() => (window as unknown as { fixtureDeliveredReplies: string[] }).fixtureDeliveredReplies.filter(command => command === "host_status").length)).toBe(deliveredBefore + 2);
    await expect(page.getByRole("alert")).toContainText("The local manager could not open");
    await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeEnabled();
  });
});
