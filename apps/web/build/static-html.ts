import { createServer, type Plugin, type ViteDevServer } from "vite";

// Rendering happens only in the build tool or development server. Delivered
// HTML and assets need no JavaScript server or filesystem access in the UI.
export function staticHtml(root: string, alias: Record<string, string>): Plugin {
  let development: ViteDevServer | undefined;
  return {
    name: "inout-static-html",
    configureServer(server) { development = server; },
    transformIndexHtml: {
      order: "pre",
      async handler(html) {
        const renderer = development ?? await createServer({
          configFile: false,
          root,
          resolve: { alias },
          server: { middlewareMode: true, watch: null, ws: false },
          appType: "custom",
          logLevel: "error",
        });
        try {
          const { render } = await renderer.ssrLoadModule("/src/render.tsx");
          const initial: { metadata: string; app: string } = render();
          return html.replace("<!--inout-metadata-->", () => initial.metadata)
            .replace("<!--inout-app-->", () => initial.app);
        } finally {
          if (!development) await renderer.close();
        }
      },
    },
  };
}
