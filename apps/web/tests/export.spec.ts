import { expect } from "@playwright/test";
import { test } from "./service";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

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

  for (const body of ["{incomplete", "null", "{}", '{"modules":[],"permissions":{}}']) {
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

  test("invalid listing entries expose folder recovery without actionable stale rows", async ({ page, service }) => {
    let corrupt = true;
    await page.route("**/api/v1/entries?path=", async route => {
      const response = await route.fetch();
      if (corrupt) await route.fulfill({ response, json: { path: "", entries: [{ name: null, path: "welcome.txt", kind: "file", size: 33, modified: null }] } });
      else await route.fulfill({ response });
    });
    await page.goto(service.url);
    const retry = page.getByRole("button", { name: "Retry folder", exact: true });
    await expect(retry).toBeEnabled();
    await expect(page.getByRole("button", { name: "Select welcome.txt", exact: true })).toHaveCount(0);
    corrupt = false;
    await retry.click();
    await expect(page.getByRole("button", { name: "Select welcome.txt", exact: true })).toBeVisible();
  });

  test("additional fields and omitted optional capability flags remain compatible", async ({ page, service }) => {
    await page.route("**/api/v1/context", async route => {
      const response = await route.fetch();
      const context = await response.json();
      delete context.permissions.rename;
      delete context.permissions.delete;
      delete context.capabilities.inline_preview;
      await route.fulfill({ response, json: { ...context, future_field: { supported: true } } });
    });
    await page.goto(service.url);
    await expect(page.getByRole("table", { name: "Shared files", exact: true })).toBeVisible();
  });

  for (const wrong of [
    { path: "another-folder", entries: [] },
    { path: "", entries: [{ name: "welcome.txt", path: "other/welcome.txt", kind: "file", size: 33, modified: null }] },
  ]) {
    test(`listing paths must describe the requested folder (${JSON.stringify(wrong)})`, async ({ page, service }) => {
      let corrupt = true;
      await page.route("**/api/v1/entries?path=", async route => {
        const response = await route.fetch();
        if (corrupt) await route.fulfill({ response, json: wrong });
        else await route.fulfill({ response });
      });
      await page.goto(service.url);
      const retry = page.getByRole("button", { name: "Retry folder", exact: true });
      await expect(retry).toBeEnabled();
      await expect(page.getByRole("button", { name: "Select welcome.txt", exact: true })).toHaveCount(0);
      corrupt = false;
      await retry.click();
      await expect(page.getByRole("button", { name: "Select welcome.txt", exact: true })).toBeVisible();
    });
  }

});

test("an invalid upload receipt stays failed even after the real file was published", async ({ page, service }) => {
  await page.route("**/api/v1/content?path=receipt.bin", async route => {
    const response = await route.fetch();
    expect(response.status()).toBe(201);
    await route.fulfill({ response, json: { entry: {} } });
  });
  await page.goto(service.url);
  await page.getByLabel("Access key", { exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  await page.getByLabel("Upload files", { exact: true }).setInputFiles({ name: "receipt.bin", mimeType: "application/octet-stream", buffer: Buffer.from("receipt validation") });
  await expect(page.getByRole("region", { name: "Transfers", exact: true }).getByText("Failed", { exact: true })).toBeVisible();
  await expect(page.getByText("Saved", { exact: true })).toHaveCount(0);
  expect(readFileSync(join(service.root, "receipt.bin"), "utf8")).toBe("receipt validation");
});

for (const wrong of [{ name: "other.bin", path: "other.bin" }, { name: "other.bin", path: "receipt.bin" }]) {
  test(`an upload receipt with mismatched path/name (${JSON.stringify(wrong)}) cannot mark the requested file saved`, async ({ page, service }) => {
    await page.route("**/api/v1/content?path=receipt.bin", async route => {
      const response = await route.fetch();
      expect(response.status()).toBe(201);
      const body = await response.json();
      await route.fulfill({ response, json: { entry: { ...body.entry, ...wrong } } });
    });
    await page.goto(service.url);
    await page.getByLabel("Access key", { exact: true }).fill(service.key);
    await page.getByRole("button", { name: "Unlock files", exact: true }).click();
    await page.getByLabel("Upload files", { exact: true }).setInputFiles({ name: "receipt.bin", mimeType: "application/octet-stream", buffer: Buffer.from("destination receipt") });
    const transfers = page.getByRole("region", { name: "Transfers", exact: true });
    await expect(transfers.getByText("Failed", { exact: true })).toBeVisible();
    await expect(transfers.getByText("Saved", { exact: true })).toHaveCount(0);
    expect(readFileSync(join(service.root, "receipt.bin"), "utf8")).toBe("destination receipt");
    expect(existsSync(join(service.root, "other.bin"))).toBe(false);
  });
}

test("a directory receipt for another destination retains creation recovery", async ({ page, service }) => {
  await page.route("**/api/v1/directories", async route => {
    const response = await route.fetch();
    expect(response.status()).toBe(201);
    const body = await response.json();
    await route.fulfill({ response, json: { entry: { ...body.entry, name: "Other", path: "Other" } } });
  });
  await page.goto(service.url);
  await page.getByLabel("Access key", { exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  await page.getByRole("button", { name: "New folder", exact: true }).click();
  const input = page.getByLabel("Folder name", { exact: true });
  await input.fill("Created");
  await page.getByRole("button", { name: "Create folder", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText("unreadable response");
  await expect(input).toHaveValue("Created");
  await expect(input).toBeEnabled();
  expect(existsSync(join(service.root, "Created"))).toBe(true);
  expect(existsSync(join(service.root, "Other"))).toBe(false);
});

test("an operation receipt for another destination retains copy recovery", async ({ page, service }) => {
  await page.route("**/api/v1/operations", async route => {
    const response = await route.fetch();
    expect(response.status()).toBe(200);
    const body = await response.json();
    await route.fulfill({ response, json: { entry: { ...body.entry, name: "other.txt", path: "other.txt" } } });
  });
  await page.goto(service.url);
  await page.getByLabel("Access key", { exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  await page.getByRole("button", { name: "Select welcome.txt", exact: true }).click();
  await page.getByRole("button", { name: "Copy", exact: true }).click();
  const input = page.getByLabel("Destination path", { exact: true });
  await input.fill("copy.txt");
  await page.getByRole("button", { name: "Copy file", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText("unreadable response");
  await expect(input).toHaveValue("copy.txt");
  await expect(input).toBeEnabled();
  expect(readFileSync(join(service.root, "copy.txt"), "utf8")).toBe("Files stay on the sharing device.\n");
  expect(existsSync(join(service.root, "other.txt"))).toBe(false);
});

for (const wrong of [{ kind: "directory", size: null }, { kind: "file", size: 1 }]) {
  test(`an upload receipt with incompatible metadata (${JSON.stringify(wrong)}) stays failed`, async ({ page, service }) => {
    await page.route("**/api/v1/content?path=metadata.bin", async route => {
      const response = await route.fetch();
      expect(response.status()).toBe(201);
      const body = await response.json();
      await route.fulfill({ response, json: { entry: { ...body.entry, ...wrong } } });
    });
    await page.goto(service.url);
    await page.getByLabel("Access key", { exact: true }).fill(service.key);
    await page.getByRole("button", { name: "Unlock files", exact: true }).click();
    await page.getByLabel("Upload files", { exact: true }).setInputFiles({ name: "metadata.bin", mimeType: "application/octet-stream", buffer: Buffer.from("metadata receipt") });
    const transfers = page.getByRole("region", { name: "Transfers", exact: true });
    await expect(transfers.getByText("Failed", { exact: true })).toBeVisible();
    await expect(transfers.getByText("Saved", { exact: true })).toHaveCount(0);
    expect(readFileSync(join(service.root, "metadata.bin"), "utf8")).toBe("metadata receipt");
  });
}

test("an upload receipt with unknown file size remains compatible", async ({ page, service }) => {
  await page.route("**/api/v1/content?path=unknown-size.bin", async route => {
    const response = await route.fetch();
    expect(response.status()).toBe(201);
    const body = await response.json();
    await route.fulfill({ response, json: { entry: { ...body.entry, size: null } } });
  });
  await page.goto(service.url);
  await page.getByLabel("Access key", { exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  await page.getByLabel("Upload files", { exact: true }).setInputFiles({ name: "unknown-size.bin", mimeType: "application/octet-stream", buffer: Buffer.from("unknown size receipt") });
  await expect(page.getByRole("region", { name: "Transfers", exact: true }).getByText("Saved", { exact: true })).toBeVisible();
  expect(readFileSync(join(service.root, "unknown-size.bin"), "utf8")).toBe("unknown size receipt");
});
