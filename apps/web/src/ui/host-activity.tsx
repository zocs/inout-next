import { useState } from "react";
import { useI18n } from "@/i18n/provider";
import { formatBytes } from "@/lib/format";

export interface HostActivity {
  access: { id: number; time_ms: number; peer: string | null; method: string; route: string; status: number }[];
  transfers: { active: number; records: { id: number; kind: "upload" | "download" | "copy"; path: string; bytes: number; total: number | null; state: "active" | "published" | "served" | "interrupted" | "failed"; started_ms: number }[] };
}
export function Activity({ activity, error }: { activity: HostActivity | null; error: boolean }) {
  const { t, locale } = useI18n();
  const [view, setView] = useState<"access" | "transfers">("transfers");
  const peers = [...new Set(activity?.access.map(record => record.peer).filter(Boolean))];
  const time = (value: number) => new Date(value).toLocaleTimeString(locale);
  const states = { active: "Transferring", published: "Saved", served: "Served", interrupted: "Interrupted", failed: "Failed" } as const;
  return <section className="host-activity" aria-labelledby="activity-title">
    <div className="activity-heading"><h3 id="activity-title">{t("Activity")}</h3><span>{t("Devices seen")}: {peers.length}</span></div>
    <div className="activity-views" role="group" aria-label={t("Activity")}>
      <button type="button" aria-pressed={view === "transfers"} onClick={() => setView("transfers")}>{t("Transfers")} ({activity?.transfers.records.length ?? 0})</button>
      <button type="button" aria-pressed={view === "access"} onClick={() => setView("access")}>{t("Access")} ({activity?.access.length ?? 0})</button>
    </div>
    {error && <p role="status">{t("Activity is unavailable")}</p>}
    {view === "transfers" ? <ul className="activity-list" aria-label={t("Transfers")}>
      {activity?.transfers.records.slice().reverse().map(record => <li key={record.id}>
        <time>{time(record.started_ms)}</time><div><strong>{record.path}</strong><span>{t(record.kind === "upload" ? "Upload" : record.kind === "download" ? "Download" : "Copy")} · {formatBytes(record.bytes, locale)}{record.total !== null ? " / " + formatBytes(record.total, locale) : ""}</span></div>
        <span data-state={record.state}>{t(states[record.state])}</span>
      </li>)}
    </ul> : <ul className="activity-list" aria-label={t("Access")}>
      {activity?.access.slice().reverse().map(record => <li key={record.id}><time>{time(record.time_ms)}</time><div><strong>{record.peer ?? t("This device")}</strong><span>{record.method} {record.route}</span></div><span>{record.status}</span></li>)}
    </ul>}
    {(view === "transfers" ? !activity?.transfers.records.length : !activity?.access.length) && !error && <p className="muted">{t("No activity yet")}</p>}
  </section>;
}
