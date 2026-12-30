import { expect } from "@playwright/test";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "./service";

function pdf() {
  const objects = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R 5 0 R] /Count 2 >>", "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << >> /Contents 4 0 R >>", "<< /Length 25 >>\nstream\n0 0 1 rg 20 20 80 80 re f\nendstream", "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << >> /Contents 6 0 R >>", "<< /Length 25 >>\nstream\n1 0 0 rg 20 20 80 80 re f\nendstream"];
  let value = "%PDF-1.4\n"; const offsets = [0];
  objects.forEach((object,index) => { offsets.push(Buffer.byteLength(value)); value += (index+1) + " 0 obj\n" + object + "\nendobj\n"; });
  const start = Buffer.byteLength(value); value += "xref\n0 7\n0000000000 65535 f \n" + offsets.slice(1).map(offset => String(offset).padStart(10,"0") + " 00000 n \n").join("");
  return value + "trailer\n<< /Size 7 /Root 1 0 R >>\nstartxref\n" + start + "\n%%EOF\n";
}
test.use({serviceOptions:{writable:false,keyed:false}});
test("bounded PDF previews render and change pages, corrupt PDFs retain download recovery", async ({page,service}) => {
  writeFileSync(join(service.root,"sample.pdf"),pdf()); writeFileSync(join(service.root,"broken.pdf"),"not a PDF");
  await page.goto(service.url); await page.getByRole("button",{name:"Select sample.pdf",exact:true}).click();
  await expect(page.getByRole("group",{name:"Preview",exact:true})).toHaveAttribute("data-phase","ready",{timeout:20000});
  const image = page.getByRole("img",{name:"Preview of sample.pdf",exact:true});
  expect(await image.evaluate((element:HTMLCanvasElement) => element.width > 0 && element.height > 0)).toBe(true);
  if (process.env.INOUT_VISUAL_REVIEW_DIR) { mkdirSync(process.env.INOUT_VISUAL_REVIEW_DIR,{recursive:true}); await page.screenshot({path:join(process.env.INOUT_VISUAL_REVIEW_DIR,"web-pdf.png"),fullPage:true}); }
  await page.getByRole("button",{name:"Next page",exact:true}).click();
  await expect(page.getByText("Page 2 of 2",{exact:true})).toBeVisible();
  await page.getByRole("button",{name:"Select broken.pdf",exact:true}).click();
  await expect(page.getByText("Could not load the preview. Download the file instead.",{exact:true})).toBeVisible();
  await expect(page.getByRole("link",{name:"Download selected broken.pdf",exact:true})).toBeVisible();
});
test("common text formats display inert contents and unavailable office/archive formats stay downloadable", async ({page,service}) => {
  const content = "<script>window.previewExecuted=true</script> 资料\n";
  for (const extension of ["txt","md","json","csv","xml","yaml","toml","rs","log","srt"]) writeFileSync(join(service.root,"sample."+extension),content);
  for (const extension of ["docx","xlsx","pptx","zip","7z","heic"]) writeFileSync(join(service.root,"sample."+extension),"unsupported data");
  await page.goto(service.url);
  for (const extension of ["txt","md","json","csv","xml","yaml","toml","rs","log","srt"]) {
    await page.getByRole("button",{name:"Select sample."+extension,exact:true}).click();
    await expect(page.getByLabel("Preview of sample."+extension,{exact:true})).toHaveText(content);
  }
  expect(await page.evaluate(() => "previewExecuted" in window)).toBe(false);
  for (const extension of ["docx","xlsx","pptx","zip","7z","heic"]) {
    await page.getByRole("button",{name:"Select sample."+extension,exact:true}).click();
    await expect(page.getByText("No preview for this file type. Download it instead.",{exact:true})).toBeVisible();
    await expect(page.getByRole("link",{name:"Download selected sample."+extension,exact:true})).toBeVisible();
  }
});

test("PNG JPEG WebP GIF BMP and ICO samples decode through the real authenticated preview route", async ({page,service}) => {
  const samples = await page.evaluate(() => {
    const canvas = document.createElement("canvas"); canvas.width = 32; canvas.height = 24;
    const context = canvas.getContext("2d")!; context.fillStyle = "#305bc8"; context.fillRect(0,0,32,24);
    return ["png","jpeg","webp"].map(type => [type,canvas.toDataURL("image/"+type).split(",")[1]]);
  });
  for (const [extension,bytes] of samples) writeFileSync(join(service.root,"photo."+extension),Buffer.from(bytes,"base64"));
  writeFileSync(join(service.root,"photo.gif"),Buffer.from("R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7","base64"));
  const bmp = Buffer.alloc(58); bmp.write("BM"); bmp.writeUInt32LE(58,2); bmp.writeUInt32LE(54,10); bmp.writeUInt32LE(40,14); bmp.writeInt32LE(1,18); bmp.writeInt32LE(1,22); bmp.writeUInt16LE(1,26); bmp.writeUInt16LE(24,28); bmp.writeUInt32LE(4,34); bmp[54]=200;
  writeFileSync(join(service.root,"photo.bmp"),bmp);
  const png = Buffer.from(samples[0][1],"base64"), ico = Buffer.alloc(22); ico.writeUInt16LE(1,2); ico.writeUInt16LE(1,4); ico[6]=32; ico[7]=24; ico.writeUInt16LE(1,10); ico.writeUInt16LE(32,12); ico.writeUInt32LE(png.length,14); ico.writeUInt32LE(22,18);
  writeFileSync(join(service.root,"photo.ico"),Buffer.concat([ico,png]));
  await page.goto(service.url);
  for (const extension of ["png","jpeg","webp","gif","bmp","ico"]) {
    await page.getByRole("button",{name:"Select photo."+extension,exact:true}).click();
    const image = page.getByRole("img",{name:"Preview of photo."+extension,exact:true});
    await expect.poll(() => image.evaluate((element:HTMLImageElement) => element.complete && element.naturalWidth > 0)).toBe(true);
    await expect(page.getByRole("group",{name:"Preview",exact:true})).toHaveAttribute("data-phase","ready");
  }
});
