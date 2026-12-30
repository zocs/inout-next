import { useEffect, useRef, useState } from "react";
import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy, type RenderTask } from "pdfjs-dist";
import workerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import type { FileApi } from "@/lib/api";
import { useI18n } from "@/i18n/provider";

GlobalWorkerOptions.workerSrc = workerUrl;
export const PDF_LIMIT = 32 * 1024 * 1024;

export default function PdfPreview({ api, path, revision, label, loaded, failed }: { api: FileApi; path: string; revision: number; label: string; loaded: () => void; failed: () => void }) {
  const {t} = useI18n(); const canvas = useRef<HTMLCanvasElement>(null);
  const [document, setDocument] = useState<PDFDocumentProxy | null>(null), [page, setPage] = useState(1);
  const callbacks = useRef({loaded, failed}); callbacks.current = {loaded, failed};
  useEffect(() => {
    let active = true; let task: ReturnType<typeof getDocument> | undefined;
    const controller = new AbortController();
    const fetchDeadline = window.setTimeout(() => controller.abort(), 20000);
    void api.previewData(path, PDF_LIMIT, controller.signal, revision).then(async bytes => {
      window.clearTimeout(fetchDeadline);
      if (!active) return;
      task = getDocument({ data: bytes, enableXfa: false, disableFontFace: true, useSystemFonts: true, useWorkerFetch: false, isOffscreenCanvasSupported: false, maxImageSize: 8_000_000 });
      let deadline = 0;
      const timeout = new Promise<never>((_, reject) => { deadline = window.setTimeout(() => { void task?.destroy().catch(() => {}); reject(new Error("PDF preview timed out")); }, 20000); });
      const pdf = await Promise.race([task.promise, timeout]).finally(() => window.clearTimeout(deadline));
      if (active) setDocument(pdf); else await task.destroy();
    }).catch(() => { if (active) callbacks.current.failed(); }).finally(() => window.clearTimeout(fetchDeadline));
    return () => { active = false; window.clearTimeout(fetchDeadline); controller.abort(); void task?.destroy().catch(() => {}); };
  }, [api, path, revision]);
  useEffect(() => {
    if (!document) return;
    let active = true; let render: RenderTask | undefined;
    let deadline = 0;
    const timeout = new Promise<never>((_, reject) => { deadline = window.setTimeout(() => {
      render?.cancel(); void document.loadingTask.destroy().catch(() => {}); reject(new Error("PDF page timed out"));
    }, 20000); });
    const work = document.getPage(page).then(async pdfPage => {
      if (!active || !canvas.current) return;
      const base = pdfPage.getViewport({scale: 1});
      const scale = Math.min(2, 1280 / base.width, 1800 / base.height, Math.sqrt(3_000_000 / (base.width * base.height)));
      const viewport = pdfPage.getViewport({scale});
      if (!Number.isFinite(viewport.width) || !Number.isFinite(viewport.height) || viewport.width <= 0 || viewport.height <= 0) throw new Error("Invalid PDF viewport");
      canvas.current.width = Math.ceil(viewport.width); canvas.current.height = Math.ceil(viewport.height);
      render = pdfPage.render({canvas: canvas.current, viewport, background: "white"}); await render.promise;
      if (active) callbacks.current.loaded();
    });
    void Promise.race([work, timeout]).catch(() => { if (active) callbacks.current.failed(); }).finally(() => window.clearTimeout(deadline));
    return () => { active = false; window.clearTimeout(deadline); render?.cancel(); };
  }, [document, page]);
  return <div className="pdf-preview"><canvas ref={canvas} role="img" aria-label={label} />
    {document && <div className="pdf-controls" role="group" aria-label={t("PDF pages")}><button type="button" className="button button-secondary" disabled={page === 1} onClick={() => setPage(value => value - 1)}>{t("Previous page")}</button><span role="status">{t("Page {0} of {1}", page, document.numPages)}</span><button type="button" className="button button-secondary" disabled={page === document.numPages} onClick={() => setPage(value => value + 1)}>{t("Next page")}</button></div>}
  </div>;
}
