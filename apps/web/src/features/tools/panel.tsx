import { useCallback, useEffect, useRef, useState } from "react";
import { useI18n } from "@/i18n/provider";
import type { SharedText } from "@/lib/contracts";
import { QrTools } from "./qr";

export function ToolsPanel({ load, publish, active = true }: { load: () => Promise<SharedText>; publish: (text: string, revision: number) => Promise<SharedText>; active?: boolean }) {
  const { t } = useI18n();
  const [view, setView] = useState<"clipboard" | "qr">("clipboard");
  const [shared, setShared] = useState<SharedText | null>(null), [draft, setDraft] = useState("");
  const [sent, setSent] = useState(false);
  const [busy, setBusy] = useState(false), [problem, setProblem] = useState(false), [copied, setCopied] = useState(false);
  const latestRevision = useRef<number | null>(null);
  const sending = useRef(false);
  const copyArea = useRef<HTMLTextAreaElement>(null);
  const pending = useRef(false), epoch = useRef(0), mounted = useRef(true);
  const refresh = useCallback(async () => {
    if (!active || pending.current || sending.current || document.visibilityState === "hidden") return;
    pending.current = true; const current = epoch.current;
    try { const value = await load(); if (mounted.current && current === epoch.current) { if (latestRevision.current !== value.revision) { setCopied(false); setSent(false); } latestRevision.current = value.revision; setShared(value); setProblem(false); } }
    catch { if (mounted.current && current === epoch.current) setProblem(true); }
    finally { pending.current = false; }
  }, [load, active]);
  useEffect(() => {
    mounted.current = true; void refresh();
    const timer = window.setInterval(() => void refresh(), 2000);
    return () => { mounted.current = false; epoch.current++; window.clearInterval(timer); };
  }, [refresh]);
  async function send() {
    if (busy || !shared) return;
    epoch.current++; sending.current = true; setBusy(true); setProblem(false); setCopied(false); setSent(false);
    try { const value = await publish(draft, shared.revision); if (mounted.current) { latestRevision.current = value.revision; setShared(value); setSent(true); } }
    catch { if (mounted.current) setProblem(true); }
    finally { sending.current = false; if (mounted.current) setBusy(false); }
  }
  const oversized = new TextEncoder().encode(draft).length > 32768;
  return <section className="tools-page" aria-label={t("Tools")}>
    <div className="activity-views" role="group" aria-label={t("Tools")}><button type="button" aria-pressed={view === "clipboard"} onClick={() => setView("clipboard")}>{t("Shared clipboard")}</button><button type="button" aria-pressed={view === "qr"} onClick={() => setView("qr")}>{t("QR generator")}</button></div>
    <div hidden={view !== "clipboard"} className="shared-text-pane">
      <label className="field">{t("Shared text")}<textarea aria-label={t("Shared text")} ref={copyArea} readOnly rows={4} value={shared?.text ?? ""} /></label>
      <button type="button" className="button button-secondary" disabled={!shared?.text} onClick={() => { if (navigator.clipboard?.writeText) { void navigator.clipboard.writeText(shared?.text ?? "").then(() => setCopied(true)).catch(() => setProblem(true)); } else { const origin = document.activeElement as HTMLElement | null; copyArea.current?.select(); const ok = document.execCommand("copy"); origin?.focus(); setCopied(ok); setProblem(!ok); } }}>{t("Copy to this device")}</button>
      <label className="field">{t("Text to share")}<textarea aria-label={t("Text to share")} rows={4} value={draft} disabled={busy} maxLength={32768} onChange={event => setDraft(event.target.value)} /></label>
      {oversized && <p role="alert">{t("Shared text exceeds 32 KiB")}</p>}
      <div className="tools-actions"><button type="button" className="button button-primary" disabled={busy || !shared || oversized} onClick={() => void send()}>{t("Send shared text")}</button><button type="button" className="button button-secondary" disabled={busy} onClick={() => void refresh()}>{t("Refresh")}</button></div>
      {problem && <p role="alert">{t("Could not update shared text. Refresh and try again.")}</p>}
      {sent && <p role="status">{t("Shared text sent")}</p>}
      {copied && <p role="status">{t("Copied")}</p>}
    </div>
    <div hidden={view !== "qr"}><QrTools /></div>
  </section>;
}
