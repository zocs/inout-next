import { test } from "node:test";
import assert from "node:assert/strict";
import { Server } from "node:net";
import { cp, mkdtemp, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { staticHtml } from "./static-html.ts";

const web = fileURLToPath(new URL("..", import.meta.url));
const template = await readFile(join(web, "index.html"), "utf8");

test("production prerender opens no listener and escapes configured product text", async () => {
  const scratch = await mkdtemp(join(tmpdir(), "inout-static-html-"));
  const root = join(scratch, "web");
  const originalListen = Server.prototype.listen;
  let listeners = 0;
  try {
    await cp(join(web, "src"), join(root, "src"), { recursive: true });
    // Resolve the real locked dependencies without installing a second tree.
    await writeFile(join(root, "package.json"), JSON.stringify({ type: "module" }));
    await symlink(join(web, "node_modules"), join(root, "node_modules"), process.platform === "win32" ? "junction" : "dir");
    const productPath = join(root, "src/generated/product.json");
    const product = JSON.parse(await readFile(productPath, "utf8"));
    product.name = "Harbor </title><script>alert(1)</script> $&";
    product.description = 'Files "quoted" <private> & local';
    await writeFile(productPath, JSON.stringify(product));
    Server.prototype.listen = function (...args) {
      listeners++;
      return originalListen.apply(this, args);
    };
    const plugin = staticHtml(root, { "@": join(root, "src") });
    const html = await plugin.transformIndexHtml.handler(template);
    assert.equal(listeners, 0, "build-time rendering must not start an HMR listener");
    assert.ok(html.includes("Harbor &lt;/title&gt;&lt;script&gt;alert(1)&lt;/script&gt; $&"));
    assert.ok(html.includes('content="Files &quot;quoted&quot; &lt;private&gt; &amp; local"'));
    assert.ok(html.includes('data-state="opening"'));
    assert.ok(!html.includes("<!--inout-app-->"));
    assert.ok(!html.includes("<script>alert(1)</script>"));
  } finally {
    Server.prototype.listen = originalListen;
    await rm(scratch, { recursive: true, force: true });
  }
});
