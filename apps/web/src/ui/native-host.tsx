"use client";

import { useI18n } from "@/i18n/provider";

import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { Eye, EyeOff, FolderOpen, Play, Square, HardDrive, ShieldCheck, House, Settings2, Wrench } from "lucide-react";
import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import serviceDefaults from "@/generated/service-defaults.json";
import product from "@/generated/product.json";
import { Header } from "./file-manager";
import { Wordmark } from "./branding";
import { SharingAddresses } from "./sharing-addresses";
import { SettingsPreferences } from "./preferences";
import { ToolsPanel } from "@/features/tools";
import { Activity, type HostActivity } from "./host-activity";
import { catalogs, describe, presentError, type MessageKey, type PresentationMessage } from "@/i18n/catalog";

import DiagnosticLoader from "@/features/diagnostics/loader";

interface HostStatus {
  root: string | null;
  selectedFiles?: string[];
  running: boolean;
  managerUrl: string | null;
  addresses: string[];
  activeSettings: {
    network: boolean;
    port: number;
    uploads: boolean;
    manage: boolean;
    authRequired: boolean;
    tools?: boolean;
    toolsPort?: number;
  } | null;
  capabilities?: {
    storageKind: "folder" | "app-private";
    chooseFolder: boolean;
    openManager: boolean;
    foregroundOnly: boolean;
    backgroundSharing?: boolean;
  };
}

const desktopCapabilities = {
  storageKind: "folder", chooseFolder: true, openManager: true, foregroundOnly: false, backgroundSharing: false,
} as const;

function sameStatus(previous: HostStatus | null, next: HostStatus) {
  if (!previous || previous.root !== next.root || previous.running !== next.running
    || previous.managerUrl !== next.managerUrl || previous.addresses.length !== next.addresses.length
    || previous.addresses.some((address, index) => address !== next.addresses[index])) return false;
  if (JSON.stringify(previous.selectedFiles ?? []) !== JSON.stringify(next.selectedFiles ?? [])) return false;
  const a = previous.activeSettings, b = next.activeSettings;
  if ((a === null) !== (b === null) || a && b && (a.network !== b.network || a.port !== b.port
    || a.uploads !== b.uploads || a.manage !== b.manage || a.authRequired !== b.authRequired || !!a.tools !== !!b.tools || a.toolsPort !== b.toolsPort)) return false;
  const c = previous.capabilities ?? desktopCapabilities, d = next.capabilities ?? desktopCapabilities;
  return c.storageKind === d.storageKind && c.chooseFolder === d.chooseFolder
    && c.openManager === d.openManager && c.foregroundOnly === d.foregroundOnly
    && !!c.backgroundSharing === !!d.backgroundSharing;
}

function nativeError(error: unknown): PresentationMessage {
  const message = typeof error === "string" ? error : error instanceof Error ? error.message : null;
  if (message && Object.hasOwn(catalogs.en, message)) return describe(message as MessageKey);
  return typeof error === "string" ? error : presentError(error, "Could not complete this action. Try again.");
}

export default function NativeHost({ onReady }: { onReady?: () => void }) {
  const { t, renderMessage, locale } = useI18n();
  const [page, setPage] = useState<"home" | "settings" | "tools">("home");
  const [shortcuts, setShortcuts] = useState<{ id: string; path: string }[]>([]);
  const [activity, setActivity] = useState<HostActivity | null>(null);
  const [activityError, setActivityError] = useState(false);
  const [background, setBackground] = useState<boolean | null>(null);
  const pageHeading = useRef<HTMLHeadingElement>(null);
  const [diagnosticsOpen, setDiagnosticsOpen] = useState(false);
  const activations = useRef<number[]>([]);
  const diagnosticOrigin = useRef<HTMLButtonElement | null>(null);
  const activateBrand = useCallback((origin: HTMLButtonElement) => {
    const now = performance.now();
    activations.current = activations.current.filter((time) => now - time <= 5_000);
    activations.current.push(now);
    if (activations.current.length >= 5) {
      activations.current = []; diagnosticOrigin.current = origin; setDiagnosticsOpen(true);
    }
  }, []);
  const closeDiagnostics = useCallback(() => {
    setDiagnosticsOpen(false);
    diagnosticOrigin.current?.focus();
  }, []);
  const [status, setStatus] = useState<HostStatus | null>(null);
  const statusRef = useRef<HostStatus | null>(null); statusRef.current = status;
  const [network, setNetwork] = useState(true);
  const [port, setPort] = useState(String(serviceDefaults.file_port));
  const [toolsPort, setToolsPort] = useState(String(serviceDefaults.tools_port));
  const [uploads, setUploads] = useState(false);
  const [manage, setManage] = useState(false);
  const [tools, setTools] = useState(false);
  const loadText = useCallback(() => invoke<import("@/lib/contracts").SharedText>("tools_status"), []);
  const publishText = useCallback((text: string, expectedRevision: number) => invoke<import("@/lib/contracts").SharedText>("publish_shared_text", { text, expectedRevision }), []);
  const [key, setKey] = useState("");
  const [activeKey, setActiveKey] = useState<{ managerUrl: string | null; value: string } | null>(null);
  const [showKey, setShowKey] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<PresentationMessage>("");
  const [statusError, setStatusError] = useState<PresentationMessage>("");
  const readinessReported = useRef(false);
  const inFlight = useRef(false);
  const refreshing = useRef(false);
  const revision = useRef(0);
  const mounted = useRef(true);
  const folderControl = useRef<HTMLButtonElement>(null);
  const retryControl = useRef<HTMLButtonElement>(null);
  const startControl = useRef<HTMLButtonElement>(null);
  const stopControl = useRef<HTMLButtonElement>(null);
  const focusAfterChange = useRef<"start" | "stop" | null>(null);
  const retryFocus = useRef<{ origin: HTMLButtonElement; destination: "folder" | "start" | "stop" | "retry" } | null>(null);

  useEffect(() => {
    // A stopped host (including no selected folder) is usable setup. An initial
    // IPC failure must expose recovery rather than hold the startup screen.
    if ((!status && !error && !statusError) || readinessReported.current) return;
    readinessReported.current = true;
    onReady?.();
  }, [status, error, statusError, onReady]);

  useEffect(() => {
    let canceled = false;
    void invoke<{ id: string; path: string }[]>("common_folders").then(value => { if (!canceled) setShortcuts(value); }).catch(() => {});
    void invoke<boolean | null>("background_mode").then(value => { if (!canceled) setBackground(value); }).catch(() => {});
    return () => { canceled = true; };
  }, []);
  useEffect(() => { pageHeading.current?.focus(); }, [page]);
  useEffect(() => { void invoke("set_native_locale", { locale }).catch(() => {}); }, [locale]);
  useEffect(() => {
    let canceled = false; let unlisten: (() => void) | undefined;
    void listen<string>("sharing-start-error", event => { if (!canceled && !inFlight.current && !statusRef.current?.running) { setPage("home"); setError(nativeError(event.payload)); } }).then(stop => { if (canceled) stop(); else unlisten = stop; }).catch(() => {});
    return () => { canceled = true; unlisten?.(); };
  }, []);

  const refresh = useCallback(async () => {
    if (inFlight.current || refreshing.current || document.visibilityState === "hidden") return;
    refreshing.current = true;
    const current = revision.current;
    try {
      const next = await invoke<HostStatus>("host_status");
      if (mounted.current && current === revision.current) {
        setStatus(previous => sameStatus(previous, next) ? previous : next);
        setStatusError("");
        if (next.activeSettings) { setPort(String(next.activeSettings.port)); if (next.activeSettings.toolsPort !== undefined) setToolsPort(String(next.activeSettings.toolsPort)); }
        if (!next.running) setActiveKey(null);
        if (next.capabilities?.backgroundSharing) { const problem = await invoke<string | null>("sharing_problem").catch(() => null); if (problem && mounted.current && current === revision.current && !next.running) { setPage("home"); setError(nativeError(problem)); } }
        try {
          const observed = await invoke<HostActivity>("host_activity");
          if (mounted.current && current === revision.current) { setActivity(previous => JSON.stringify(previous) === JSON.stringify(observed) ? previous : observed); setActivityError(false); }
        } catch { if (mounted.current && current === revision.current) setActivityError(true); }
      }
    } catch (error) {
      if (mounted.current && current === revision.current) setStatusError(nativeError(error));
    } finally {
      refreshing.current = false;
    }
  }, []);

  useEffect(() => {
    mounted.current = true;
    void refresh();
    const timer = window.setInterval(() => void refresh(), 2_000);
    const focused = () => void refresh();
    window.addEventListener("focus", focused);
    document.addEventListener("visibilitychange", focused);
    return () => { mounted.current = false; window.clearInterval(timer); window.removeEventListener("focus", focused); document.removeEventListener("visibilitychange", focused); };
  }, [refresh]);

  useEffect(() => {
    const target = focusAfterChange.current;
    if (busy || !target || (target === "stop") !== !!status?.running) return;
    (target === "stop" ? stopControl : startControl).current?.focus();
    focusAfterChange.current = null;
  }, [busy, status?.running]);

  useEffect(() => {
    const task = retryFocus.current;
    if (busy || !task) return;
    retryFocus.current = null;
    if (document.activeElement !== document.body && !task.origin.contains(document.activeElement)) return;
    const control = task.destination === "folder" ? folderControl : task.destination === "start" ? startControl : task.destination === "stop" ? stopControl : retryControl;
    control.current?.focus();
  }, [busy, status, error]);

  async function act(action: () => Promise<void>) {
    if (inFlight.current) return;
    inFlight.current = true; revision.current += 1; setBusy(true); setError(""); setStatusError("");
    try { await action(); }
    catch (error) { if (mounted.current) setError(nativeError(error)); }
    finally { inFlight.current = false; if (mounted.current) setBusy(false); }
  }

  async function retry(origin: HTMLButtonElement) {
    if (inFlight.current) return;
    const owned = origin.contains(document.activeElement);
    await act(async () => {
      let destination: "folder" | "start" | "stop" | "retry" = "retry";
      try {
        const next = await invoke<HostStatus>("host_status");
        if (mounted.current) {
          setStatus(next);
          destination = next.running ? "stop" : next.capabilities?.chooseFolder === false ? "start" : "folder";
        }
      } finally {
        if (owned && mounted.current) retryFocus.current = { origin, destination };
      }
    });
  }

  async function selectShortcut(id: string) {
    await act(async () => {
      const next = await invoke<HostStatus>("select_common_folder", { id });
      if (mounted.current) setStatus(next);
    });
  }

  async function change(command: "choose_folder" | "choose_files" | "stop_service") {
    await act(async () => {
      const next = await invoke<HostStatus>(command);
      if (mounted.current) {
        if (command === "stop_service") {
          setActiveKey(null); setShowKey(false);
          if (!next.running) focusAfterChange.current = "start";
        }
        setStatus(next);
      }
    });
  }

  useEffect(() => { if (page === "tools" && (!status?.running || !status.activeSettings?.tools)) setPage("home"); }, [page, status]);

  const validPort = /^\d+$/.test(port) && Number(port) <= 65_535 && (!tools || /^\d+$/.test(toolsPort) && Number(toolsPort) <= 65_535);
  const capabilities = status?.capabilities ?? desktopCapabilities;
  const privateStorage = capabilities.storageKind === "app-private";
  const mobile = privateStorage || !!capabilities.backgroundSharing || capabilities.foregroundOnly;
  const filesSelected = !!status?.selectedFiles?.length;
  const ready = !!status?.root && !status.running && validPort;
  const settings = status?.running ? status.activeSettings : null;
  const shownNetwork = settings?.network ?? (capabilities.openManager ? network : true);
  const shownPort = settings ? String(settings.port) : port;
  const shownUploads = filesSelected ? false : settings?.uploads ?? uploads;
  const shownManage = filesSelected ? false : settings?.manage ?? manage;
  const shownKey = status?.running
    ? settings?.authRequired && activeKey?.managerUrl === status.managerUrl ? activeKey?.value ?? "" : ""
    : key;

  async function start(event: FormEvent) {
    event.preventDefault();
    if (!ready) return;
    await act(async () => {
      const next = await invoke<HostStatus>("start_service", { options: {
        network: capabilities.openManager ? network : true,
        port: Number(port), uploads: shownUploads, manage: shownManage, key: key.trim() ? key : null, ...(tools ? { tools: true, toolsPort: Number(toolsPort) } : {}),
      } });
      if (mounted.current) {
        setActiveKey(key.trim() ? { managerUrl: next.managerUrl, value: key } : null);
        if (next.running) {
          focusAfterChange.current = "stop";
          if (next.activeSettings) { setPort(String(next.activeSettings.port)); if (next.activeSettings.toolsPort !== undefined) setToolsPort(String(next.activeSettings.toolsPort)); }
        }
        setStatus(next); setShowKey(false); setActivity({access:[],transfers:{active:0,records:[]}}); setActivityError(false);
      }
    });
  }

  const serviceAction = <div className="form-actions">{status?.running
            ? <button key="stop" ref={stopControl} type="button" className="button button-secondary" disabled={busy} onClick={() => void change("stop_service")}><Square size={16} aria-hidden="true" />{busy ? t("Working…") : t("Stop sharing")}</button>
            : <button key="start" ref={startControl} type="submit" className="button button-primary" disabled={busy || !ready}><Play size={17} aria-hidden="true" />{busy ? t("Working…") : t("Start sharing")}</button>}
          </div>;

  return <div className={mobile ? "native-app native-mobile" : "native-app"}>
    <Header product={product} onBrandActivate={activateBrand} hidePreferences statusLabel={status?.running ? t("Sharing is active") : t("Sharing is stopped.")} touchFriendly={privateStorage || !!capabilities.backgroundSharing} />
    <main className={`host-main${privateStorage || capabilities.backgroundSharing ? " host-touch" : ""}`}>
      <nav className="host-navigation" aria-label={t("Places")}>
        <button type="button" aria-current={page === "home" ? "page" : undefined} onClick={() => setPage("home")}><House size={18} aria-hidden="true" /><span>{t("Home")}</span></button>
        {status?.running && settings?.tools && <button type="button" aria-current={page === "tools" ? "page" : undefined} onClick={() => setPage("tools")}><Wrench size={18} aria-hidden="true" /><span>{t("Tools")}</span></button>}
        <button type="button" aria-current={page === "settings" ? "page" : undefined} onClick={() => setPage("settings")}><Settings2 size={18} aria-hidden="true" /><span>{t("Settings")}</span></button>
      </nav>
      <div className="host-heading"><h2 ref={pageHeading} tabIndex={-1}>{page === "settings" ? t("Settings") : page === "tools" ? t("Tools") : privateStorage ? t("Share files") : t("Share a folder")}</h2></div>
      {(error || statusError) && <p className="notice error" role="alert">{renderMessage(error || statusError)}</p>}
      <section hidden={page !== "settings"} className="host-settings-page" aria-label={t("Settings")}>
        <SettingsPreferences />
        {background !== null && <fieldset className="preferences-group"><legend>{t("Background mode")}</legend><label className="checkbox-field"><input type="checkbox" checked={background} disabled={busy} onChange={event => { const enabled = event.target.checked; const previous = background; setBackground(enabled); void act(async () => { try { await invoke("set_background_mode", { enabled }); } catch (error) { if (mounted.current) setBackground(previous); throw error; } }); }} />{t("Keep sharing when the window closes")}</label></fieldset>}
        {capabilities.foregroundOnly && <p>{t("Keep this app open while sharing.")}</p>}
        {capabilities.backgroundSharing && <p>{t("Android uses a sharing notification while the service runs.")}</p>}
        <section className="host-about"><h3>{t("About")}</h3><p>© 2027 Zachary Jiang</p><p>{t("Perhaps a friendlier file transfer tool that puts you in control.")}</p><p><a href="https://github.com/zocs" target="_blank" rel="noopener noreferrer">@zocs</a></p><span>{product.name} {product.version}</span></section>
        <button type="button" className="button button-secondary" onClick={() => setPage("home")}>{t("Close")}</button>
      </section>
      {status?.running && settings?.tools && <section hidden={page !== "tools"}><ToolsPanel load={loadText} publish={publishText} /><button type="button" className="button button-secondary" onClick={() => setPage("home")}>{t("Home")}</button></section>}
      <div hidden={page !== "home"}>
      {capabilities.foregroundOnly && <p className="notice" role="note">{t("Keep this app open while sharing.")}</p>}
      <p className="visually-hidden" role="status" aria-live="polite" aria-atomic="true">{status ? status.running ? t("Sharing is active.") : t("Sharing is stopped.") : ""}</p>
      {!status ? <>{error || statusError || busy ? <button ref={retryControl} type="button" className="button button-secondary" disabled={busy} onClick={(event) => void retry(event.currentTarget)}>{busy ? t("Connecting…") : t("Try again")}</button>
        : <p role="status">{t("Connecting to the app…")}</p>}</> : <div className="host-layout" data-running={status.running}>
        <form className="host-settings" onSubmit={start}>
          {status.running && serviceAction}
          {!privateStorage && <section className="host-section" aria-labelledby="host-folder-title"><h3 id="host-folder-title"><HardDrive size={18} aria-hidden="true" />{t(filesSelected ? "Selected files" : "Shared folder")}</h3>
            {!privateStorage && <p className="host-root">{filesSelected ? status.selectedFiles!.join(" · ") : status.root ?? t("No folder selected")}</p>}
            {capabilities.chooseFolder && <button ref={folderControl} type="button" className="button button-secondary" hidden={status.running} disabled={busy || status.running} onClick={() => void change("choose_folder")}><FolderOpen size={18} aria-hidden="true" />{t("Choose folder")}</button>}
            {capabilities.openManager && capabilities.chooseFolder && <button type="button" className="button button-secondary" hidden={status.running} disabled={busy || status.running} onClick={() => void change("choose_files")}>{t("Choose files")}</button>}
            {capabilities.chooseFolder && shortcuts.length > 0 && <div hidden={status.running} className="host-shortcuts" role="group" aria-label={t("Common folders")}>{shortcuts.map(folder => {
              const names = { downloads: "Downloads", pictures: "Pictures", camera: "Camera", documents: "Documents", desktop: "Desktop" } as const;
              if (!(folder.id in names)) return null;
              return <button key={folder.id} type="button" title={folder.path} aria-pressed={status.root === folder.path} disabled={busy || status.running} onClick={() => void selectShortcut(folder.id)}>{t(names[folder.id as keyof typeof names])}</button>;
            })}</div>}
          </section>}
          {!status.running && serviceAction}
          <details className="host-access-details" open={!status.running}><summary>{t("Access settings")}</summary><div className="host-access-content">
          <fieldset className="host-section host-options" disabled={busy || status.running}><legend>{t("Access settings")}</legend>
            {status.running && !settings ? <p className="muted">{t("Active settings are unavailable. Stop sharing to configure a new session.")}</p> : <>
            {capabilities.openManager && <>
              <label className="checkbox-field"><input type="checkbox" checked={shownNetwork} onChange={(event) => setNetwork(event.target.checked)} />{t("Share on the local network")}</label>
            </>}
            <label className="field host-port">{t("Port")}<input type="number" min="0" max="65535" step="1" required value={shownPort} onChange={(event) => setPort(event.target.value)} /></label>
            {(status.running ? !!settings?.tools : tools) && <label className="field host-port">{t("Tools port")}<input type="number" min="0" max="65535" step="1" required value={settings?.toolsPort !== undefined ? String(settings.toolsPort) : toolsPort} onChange={event => setToolsPort(event.target.value)} /></label>}
            <label className="checkbox-field"><input type="checkbox" checked={status.running ? !!settings?.tools : tools} onChange={event => setTools(event.target.checked)} />{t("Enable shared clipboard and tools")}</label>
            <div className="host-permissions"><label className="checkbox-field"><input type="checkbox" disabled={filesSelected} checked={shownUploads} onChange={(event) => setUploads(event.target.checked)} />{t("Allow uploads")}</label>
              <label className="checkbox-field"><input type="checkbox" disabled={filesSelected} checked={shownManage} onChange={(event) => setManage(event.target.checked)} />{t("Allow file management")}</label></div>
            </>}
          </fieldset>
          <section className="host-section" aria-labelledby="host-key-title"><h3 id="host-key-title"><ShieldCheck size={18} aria-hidden="true" />{t("Access key")}</h3>
            {settings?.authRequired && !shownKey && <p className="host-session-note">{t("An access key is configured.")}</p>}
            {!settings?.authRequired && <p className="host-session-note">{t("Optional · required to delete files")}</p>}
            <div className="host-key-row"><label className="field"><span className="visually-hidden">{t("Access key")}</span><input type={showKey ? "text" : "password"} autoComplete="off" value={shownKey} disabled={busy} readOnly={status.running} onChange={(event) => setKey(event.target.value)} /></label>
              <button type="button" className="icon-button" aria-label={showKey ? t("Hide access key") : t("Show access key")} aria-pressed={showKey} disabled={busy || (status.running && !shownKey)} onClick={() => setShowKey((value) => !value)}>{showKey ? <EyeOff size={18} aria-hidden="true" /> : <Eye size={18} aria-hidden="true" />}</button></div>
            <button type="button" className="button button-secondary" disabled={busy || status.running} onClick={() => void act(async () => { const next = await invoke<string>("create_access_key"); if (mounted.current) setKey(next); })}>{t("Generate access key")}</button>
          </section>
          </div></details>
        </form>
        <aside className="host-connection" data-running={status.running} data-compact={privateStorage && !status.running || undefined} aria-labelledby="connection-title"><h3 id="connection-title"><span className="sharing-state-dot" aria-hidden="true" />{status.running ? t("Sharing is active") : t("Ready when you are")}</h3>
          {status.running ? <>
            <SharingAddresses key={status.managerUrl} localAddress={capabilities.foregroundOnly ? null : status.managerUrl} addresses={status.addresses} nativeClipboard={!!capabilities.backgroundSharing} allowOpen={!capabilities.foregroundOnly} toolsEnabled={!!settings?.tools} toolsPort={settings?.toolsPort} />
            {settings?.tools && <button type="button" className="button button-secondary" onClick={() => setPage("tools")}>{t("Open tools")}</button>}
            {capabilities.openManager && <button className="button button-primary" disabled={busy} onClick={() => void act(async () => { await invoke("open_manager"); })}>{t("Open file manager")}</button>}
          </> : null}
        </aside>
      </div>}
      {(status?.running || activity?.access.length || activity?.transfers.records.length) ? <Activity activity={activity} error={activityError} /> : null}
      </div>
      {diagnosticsOpen && <DiagnosticLoader serviceRunning={!!status?.running} onClose={closeDiagnostics} />}
    </main>
    <footer className="app-footer"><span><Wordmark name={product.name} /> {product.version}</span></footer>
  </div>;
}
