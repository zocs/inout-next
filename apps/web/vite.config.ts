import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { staticHtml } from "./build/static-html.ts";

const root = fileURLToPath(new URL(".", import.meta.url));
const alias = { "@": fileURLToPath(new URL("./src", import.meta.url)) };

export default defineConfig({
  plugins: [react(), staticHtml(root, alias)],
  resolve: { alias },
  server: { host: "localhost", port: 3100, strictPort: true },
  build: {
    outDir: "out",
    assetsDir: "_next",
    // Retain the existing modern-browser floor; older-device support needs a
    // separate fallback and actual device checks.
    target: ["chrome111", "edge111", "firefox111", "safari16.4"],
  },
});
