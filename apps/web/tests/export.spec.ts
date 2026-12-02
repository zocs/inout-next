import { expect } from "@playwright/test";
import { test } from "./service";

test.describe("static application export", () => {
  test.use({ serviceOptions: { writable: false, modules: "files" } });

  test("initial HTML delivers the startup and only local application resources", async ({ browser, request, service }) => {
    const response = await request.get(service.url);
    expect(response.ok()).toBe(true);
    const html = await response.text();
    // The static manager has no streamed server-component payload to consume.
    // Shipping that payload adds unused framework work to every cold load.
    expect(html).not.toContain("self.__next_f");
    const context = await browser.newContext({ javaScriptEnabled: false });
    try {
      const page = await context.newPage();
      await page.goto(service.url);
      await expect(page).toHaveTitle("inout");
      await expect(page.getByRole("status", { name: "Opening inout", exact: true })).toBeVisible();
      const resources = await page.locator("script[src], link[rel='stylesheet'], link[rel='modulepreload']").evaluateAll(elements =>
        elements.map(element => element.getAttribute(element.tagName === "SCRIPT" ? "src" : "href")!));
      expect(resources.length).toBeGreaterThanOrEqual(2);
      for (const resource of resources) {
        expect(resource).toMatch(/^\/_next\//);
        const asset = await request.get(service.url + resource);
        expect(asset.ok()).toBe(true);
      }
    } finally { await context.close(); }
  });

  for (const body of ["{incomplete", "null"]) {
    test(`an unreadable successful context (${body}) exposes recovery and can retry`, async ({ page, service }) => {
      let corrupt = true;
      await page.route("**/api/v1/context", async route => {
        const response = await route.fetch();
        if (corrupt) await route.fulfill({ response, status: 200, contentType: "application/json", body });
        else await route.fulfill({ response });
      });
      await page.goto(service.url);
      await expect(page.getByRole("heading", { name: "Cannot connect", exact: true })).toBeVisible();
      const retry = page.getByRole("button", { name: "Try again", exact: true });
      await expect(retry).toBeEnabled();
      corrupt = false;
      await retry.click();
      await expect(page.getByRole("table", { name: "Shared files", exact: true })).toBeVisible();
    });
  }
});
