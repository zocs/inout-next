import { expect } from "@playwright/test";
import { test } from "./service";
import { installNativeBoundary } from "./native-boundary";

test.describe("tools on the real service", () => {
  test.use({ serviceOptions: { writable: false, keyed: false, modules: "files,tools" } });
  test("files and tools stay in the same sidebar and browser history restores the page", async ({page,service}) => {
    await page.goto(service.url);
    const rail=page.getByRole("navigation",{name:"Places",exact:true});
    await expect(rail.getByRole("link",{name:"Go to shared folder",exact:true})).toHaveAttribute("aria-current","page");
    await expect(page.getByRole("toolbar").getByRole("link",{name:"Tools",exact:true})).toHaveCount(0);
    const tools=rail.getByRole("link",{name:"Tools",exact:true});
    const folderBox=await rail.getByRole("link",{name:"Go to shared folder",exact:true}).boundingBox();
    const toolsBox=await tools.boundingBox();
    expect(toolsBox!.y).toBeGreaterThan(folderBox!.y+folderBox!.height);
    await tools.click();
    await expect(page.getByRole("heading",{name:"Tools",exact:true})).toBeVisible();
    await expect(tools).toHaveAttribute("aria-current","page");
    await expect(rail.getByRole("link",{name:"Go to shared folder",exact:true})).toBeVisible();
    await page.goBack();
    await expect(page.getByRole("table",{name:"Shared files",exact:true})).toBeVisible();
    await page.goForward();
    await expect(page.getByRole("heading",{name:"Tools",exact:true})).toBeVisible();
    await rail.getByRole("link",{name:"Go to shared folder",exact:true}).click();
    await expect(page.getByRole("table",{name:"Shared files",exact:true})).toBeVisible();
    await page.setViewportSize({width:390,height:844});
    await expect(tools).toBeVisible();await tools.click();
    await expect(page.getByRole("heading",{name:"Tools",exact:true})).toBeVisible();
    expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  });
  test("shared clipboard updates across two visitors and markup stays inert", async ({ page, service, browser }) => {
    await page.goto(service.url + "/?view=tools");
    await expect(page.getByRole("heading", { name: "Tools", exact: true })).toBeVisible();
    await page.getByLabel("Text to share", { exact: true }).fill("<script>window.toolExecuted=true</script> 资料");
    await page.getByRole("button", { name: "Send shared text", exact: true }).click();
    await expect(page.getByLabel("Shared text", { exact: true })).toHaveValue("<script>window.toolExecuted=true</script> 资料");
    const other = await browser.newPage();
    try {
      await other.goto(service.url + "/?view=tools");
      await expect(other.getByLabel("Shared text", { exact: true })).toHaveValue("<script>window.toolExecuted=true</script> 资料");
      expect(await other.evaluate(() => "toolExecuted" in window)).toBe(false);
    } finally { await other.close(); }
  });
  test("switching sidebar pages preserves unsent text and QR input", async ({ page, service }) => {
    await page.goto(service.url + "/?view=tools");
    await page.getByLabel("Text to share", { exact: true }).fill("unsent draft");
    await page.getByRole("button", { name: "QR generator", exact: true }).click();
    await page.getByLabel("Text or URL", { exact: true }).fill("https://example.com/draft");
    const rail = page.getByRole("navigation", { name: "Places", exact: true });
    await rail.getByRole("link", { name: "Go to shared folder", exact: true }).click();
    await expect(page.getByRole("table", { name: "Shared files", exact: true })).toBeVisible();
    await rail.getByRole("link", { name: "Tools", exact: true }).click();
    await expect(page.getByLabel("Text or URL", { exact: true })).toHaveValue("https://example.com/draft");
    await page.getByRole("button", { name: "Shared clipboard", exact: true }).click();
    await expect(page.getByLabel("Text to share", { exact: true })).toHaveValue("unsent draft");
  });
  test("QR generator supports multiple entries, styles and an offline SVG download", async ({ page, service }) => {
    await page.goto(service.url + "/?view=tools");
    await page.getByRole("button", { name: "QR generator", exact: true }).click();
    await page.getByLabel("Text or URL", { exact: true }).fill("https://example.com/资料");
    await page.getByRole("button", { name: "Generate QR code", exact: true }).click();
    await expect(page.getByRole("img", { name: "QR code for https://example.com/资料", exact: true })).toBeVisible();
    await page.getByRole("button", { name: "Add QR code", exact: true }).click();
    await expect(page.getByLabel("Text or URL", { exact: true })).toHaveCount(2);
    await page.locator(".qr-options summary").click();
    await page.getByLabel("Style", { exact: true }).selectOption("dots");
    await expect(page.locator(".tool-qr circle").first()).toHaveCount(1);
    const download = page.waitForEvent("download");
    await page.getByRole("link", { name: "Save SVG", exact: true }).click();
    expect((await download).suggestedFilename()).toBe("qr-code.svg");
  });
});
test("disabled tools expose neither a toolbar action nor the tools page", async ({ page, service }) => {
  await page.goto(service.url + "/?view=tools");
  await page.getByRole("textbox", { name: "Access key", exact: true }).fill(service.key);
  await page.getByRole("button", { name: "Unlock files", exact: true }).click();
  await expect(page.getByRole("table", { name: "Shared files", exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Tools", exact: true })).toHaveCount(0);
  await expect(page.getByRole("link", { name: "Tools", exact: true })).toHaveCount(0);
});
test("native tools are opt-in, share their address and preserve the running service", async ({ page, service }) => {
  const boundary = await installNativeBoundary(page, service.url, { initialDownloads: true });
  await page.goto("http://tauri.localhost");
  await page.getByLabel("Enable shared clipboard and tools", { exact: true }).check();
  await page.getByRole("button", { name: "Start sharing", exact: true }).click();
  await expect(page.getByRole("link", { name: "http://192.168.1.20:7200/?view=tools", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Open tools", exact: true }).click();
  await page.getByLabel("Text to share", { exact: true }).fill("手机和电脑");
  await page.getByRole("button", { name: "Send shared text", exact: true }).click();
  await expect(page.getByLabel("Shared text", { exact: true })).toHaveValue("手机和电脑");
  await page.getByLabel("Text to share", {exact:true}).fill("unsent draft");
  await page.getByRole("button",{name:"Settings",exact:true}).click();
  await page.locator(".host-settings-page").getByRole("button",{name:"简体中文",exact:true}).click();
  await page.getByRole("button",{name:"工具",exact:true}).click();
  await expect(page.getByLabel("发送文本",{exact:true})).toHaveValue("unsent draft");
  await page.getByRole("button",{name:"设置",exact:true}).click();
  await page.locator(".host-settings-page").getByRole("button",{name:"English",exact:true}).click();
  await page.getByRole("button",{name:"Tools",exact:true}).click();
  await page.getByRole("button", { name: "Home", exact: true }).first().click();
  expect(boundary.state.running).toBe(true);
  await expect(page.getByRole("button", { name: "Stop sharing", exact: true })).toBeVisible();
});
