import { expect } from "@playwright/test";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "./service";

test("long file pages expose return to top without changing selection or a rename draft", async ({ page, service }) => {
  mkdirSync(join(service.root, "many"));
  for (let i = 0; i < 90; i++) writeFileSync(join(service.root, "many", `file-${String(i).padStart(3, "0")}.txt`), "scroll fixture");
  await page.goto(service.url);
  await page.getByLabel("Access key", { exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  await page.getByRole("button", { name: "Open many", exact: true }).click();
  await page.getByRole("button", { name: "Select file-000.txt", exact: true }).click();
  await page.getByRole("button", { name: "Rename", exact: true }).click();
  await page.getByLabel("New name", { exact: true }).fill("retained-draft.txt");
  await page.evaluate(() => scrollTo(0, 0));
  const top = page.getByRole("button", { name: "Back to top", exact: true });
  await expect(top).toBeHidden();
  await page.evaluate(() => scrollTo(0, document.documentElement.scrollHeight));
  await expect(top).toBeVisible();
  await top.click();
  await expect.poll(() => page.evaluate(() => scrollY)).toBe(0);
  await expect(page.locator(".folder-heading h2")).toBeFocused();
  await expect(top).toBeHidden();
  await expect(page.getByLabel("New name", { exact: true })).toHaveValue("retained-draft.txt");
  await expect(page.locator(".selection-panel")).toContainText("file-000.txt");
  expect(new URL(page.url()).searchParams.get("path")).toBe("many");
});

test("left rail keeps device context and permission advice in distinct readable paragraphs", async ({ page, service }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(service.url);
  await page.getByLabel("Access key", { exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  const note = page.locator(".rail-note");
  await note.locator("summary").click();
  await expect(note.locator("p")).toHaveCount(3);
  for (const [locale, language] of [["en", "Language"], ["zh-Hans", "Language"], ["zh-Hant", "语言"]]) {
    await page.getByLabel(language, { exact: true }).selectOption(locale);
    const paragraphs = await note.locator("p").evaluateAll(elements => elements.map(element => {
      const rect = element.getBoundingClientRect();
      const css = getComputedStyle(element);
      return { top: rect.top, bottom: rect.bottom, width: rect.width, fontSize: parseFloat(css.fontSize), lineHeight: parseFloat(css.lineHeight), scrollWidth: element.scrollWidth };
    }));
    for (let i = 0; i < paragraphs.length; i++) {
      expect(paragraphs[i].fontSize).toBeGreaterThanOrEqual(13);
      expect(paragraphs[i].lineHeight).toBeGreaterThanOrEqual(paragraphs[i].fontSize * 1.5);
      expect(paragraphs[i].scrollWidth).toBeLessThanOrEqual(Math.ceil(paragraphs[i].width));
      if (i) expect(paragraphs[i].top - paragraphs[i - 1].bottom).toBeGreaterThanOrEqual(10);
    }
  }
});

test("return to top follows locale, reduced motion and viewport while short pages keep it hidden", async ({ page, service }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto(service.url);
  await page.getByLabel("Access key", { exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  await expect(page.getByRole("button", { name: "Back to top", exact: true })).toBeHidden();
  for (let i = 0; i < 60; i++) writeFileSync(join(service.root, `row-${i}.txt`), "scroll fixture");
  await page.getByRole("button", { name: "Refresh folder", exact: true }).click();
  for (const [locale, language, topLabel] of [["zh-Hans", "Language", "回到顶部"], ["zh-Hant", "语言", "回到頂端"]]) {
    await page.getByLabel(language, { exact: true }).selectOption(locale);
    for (const width of [320, 390, 1440]) {
      await page.setViewportSize({ width, height: 900 });
      await page.evaluate(() => scrollTo(0, 700));
      const top = page.getByRole("button", { name: topLabel, exact: true });
      await expect(top).toBeVisible();
      const box = (await top.boundingBox())!;
      expect(box.width).toBeGreaterThanOrEqual(48);
      expect(box.height).toBeGreaterThanOrEqual(48);
      expect(box.x + box.width).toBeLessThanOrEqual(width);
      expect(box.y + box.height).toBeLessThanOrEqual(880);
      await top.focus();
      await page.keyboard.press("Enter");
      await expect.poll(() => page.evaluate(() => scrollY)).toBe(0);
      await expect(page.locator(".folder-heading h2")).toBeFocused();
      await expect(top).toBeHidden();
    }
  }
});

test("return to top preserves an upload with its real publication reply held", async ({ page, service }) => {
  for (let i = 0; i < 60; i++) writeFileSync(join(service.root, `row-${i}.txt`), "scroll fixture");
  await page.goto(service.url);
  await page.getByLabel("Access key", { exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  let release: (() => void) | undefined;
  const held = new Promise<void>(resolve => { release = resolve; });
  let responseReady = false;
  await page.route("**/api/v1/content?*", async route => {
    if (route.request().method() !== "PUT") { await route.continue(); return; }
    const response = await route.fetch();
    responseReady = true;
    await held;
    await route.fulfill({ response });
  });
  const bytes = Buffer.from("The original upload remains owned while returning to the top.\n");
  await page.getByLabel("Upload files", { exact: true }).setInputFiles({ name: "scroll-upload.txt", mimeType: "text/plain", buffer: bytes });
  await expect.poll(() => responseReady).toBe(true);
  const phase = await page.locator(".transfer-panel").getByRole("status").innerText();
  expect(["Uploading", "Saving…"]).toContain(phase);
  await page.evaluate(() => scrollTo(0, 700));
  await page.getByRole("button", { name: "Back to top", exact: true }).click();
  await expect.poll(() => page.evaluate(() => scrollY)).toBe(0);
  await expect(page.locator(".transfer-panel").getByRole("status")).toHaveText(phase);
  release!();
  await expect(page.locator(".transfer-panel").getByRole("status")).toHaveText("Saved");
  expect(readFileSync(join(service.root, "scroll-upload.txt"))).toEqual(bytes);
});

test("an open delete dialog retains focus and blocks background return-to-top activation", async ({ page, service }) => {
  for (let i = 0; i < 60; i++) writeFileSync(join(service.root, `row-${i}.txt`), "scroll fixture");
  await page.goto(service.url);
  await page.getByLabel("Access key", { exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  await page.getByRole("button", { name: "Select welcome.txt", exact: true }).click();
  await page.getByRole("button", { name: "Delete", exact: true }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toBeVisible();
  await page.evaluate(() => scrollTo(0, 700));
  const top = page.getByRole("button", { name: "Back to top", exact: true });
  await expect(top).toBeVisible();
  const before = await page.evaluate(() => scrollY);
  await top.evaluate(element => (element as HTMLButtonElement).click());
  expect(await page.evaluate(() => scrollY)).toBe(before);
  expect(await dialog.evaluate(element => element.contains(document.activeElement))).toBe(true);
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
});
