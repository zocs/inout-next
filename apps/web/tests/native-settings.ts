import type { Page } from "@playwright/test";

export async function nativeSettings(page: Page, locale?: string, theme?: string) {
  await page.getByRole("button", { name: /^(Settings|设置|設定)$/ }).click();
  const settings = page.locator(".host-settings-page");
  if (locale) {
    const label = { en: "English", "zh-Hans": "简体中文", "zh-Hant": "繁體中文" }[locale];
    if (!label) throw new Error("Unknown fixture locale");
    await settings.getByRole("button", { name: label, exact: true }).click();
  }
  if (theme) await settings.locator('button[data-preference="' + theme + '"]').click();
  await settings.getByRole("button", { name: /^(Close|关闭|關閉)$/ }).click();
}
