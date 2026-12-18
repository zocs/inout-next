"use client";

import { useI18n } from "@/i18n/provider";

import { invoke } from "@tauri-apps/api/core";
import { Eye, EyeOff, FolderOpen, Play, Square } from "lucide-react";
import { lazy, Suspense, useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import product from "@/generated/product.json";
import { Header } from "./file-manager";
import { Wordmark } from "./branding";
import { SharingAddresses } from "./sharing-addresses";
import { presentError, type PresentationMessage } from "@/i18n/catalog";

const DiagnosticPanel = lazy(() => import("@/features/diagnostics/panel"));

interface HostStatus {
  root: string | null;
  running: boolean;
  managerUrl: string | null;
  addresses: string[];
  activeSettings: {
    network: boolean;
    port: number;
    uploads: boolean;
    manage: boolean;
    authRequired: boolean;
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
  const a = previous.activeSettings, b = next.activeSettings;
  if ((a === null) !== (b === null) || a && b && (a.network !== b.network || a.port !== b.port
    || a.uploads !== b.uploads || a.manage !== b.manage || a.authRequired !== b.authRequired)) return false;
  const c = previous.capabilities ?? desktopCapabilities, d = next.capabilities ?? desktopCapabilities;
  return c.storageKind === d.storageKind && c.chooseFolder === d.chooseFolder
    && c.openManager === d.openManager && c.foregroundOnly === d.foregroundOnly
    && !!c.backgroundSharing === !!d.backgroundSharing;
}

function nativeError(error: unknown): PresentationMessage {
  return typeof error === "string" ? error : presentError(error, "The native action failed. Try again.");
}

export default function NativeHost({ onReady }: { onReady?: () => void }) {
  const { t, renderMessage } = useI18n();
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
  const [network, setNetwork] = useState(false);
  const [port, setPort] = useState("5050");
  const [uploads, setUploads] = useState(false);
  const [manage, setManage] = useState(false);
  const [key, setKey] = useState("");
  const [activeKey, setActiveKey] = useState<{ managerUrl: string | null; value: string } | null>(null);
  const [showKey, setShowKey] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<PresentationMessage>("");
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
    if ((!status && !error) || readinessReported.current) return;
    readinessReported.current = true;
    onReady?.();
  }, [status, error, onReady]);

  const refresh = useCallback(async () => {
    if (inFlight.current || refreshing.current || document.visibilityState === "hidden") return;
    refreshing.current = true;
    const current = revision.current;
    try {
      const next = await invoke<HostStatus>("host_status");
      if (mounted.current && current === revision.current) {
        setStatus(previous => sameStatus(previous, next) ? previous : next);
        if (next.activeSettings) setPort(String(next.activeSettings.port));
        if (!next.running) setActiveKey(null);
      }
    } catch (error) {
      if (mounted.current && current === revision.current) setError(nativeError(error));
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
    inFlight.current = true; revision.current += 1; setBusy(true); setError("");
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

  async function change(command: "choose_folder" | "stop_service") {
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

  const validPort = /^\d+$/.test(port) && Number(port) <= 65_535;
  const capabilities = status?.capabilities ?? desktopCapabilities;
  const privateStorage = capabilities.storageKind === "app-private";
  const ready = !!status?.root && !status.running && validPort;
  const settings = status?.running ? status.activeSettings : null;
  const shownNetwork = settings?.network ?? (capabilities.openManager ? network : true);
  const shownPort = settings ? String(settings.port) : port;
  const shownUploads = settings?.uploads ?? uploads;
  const shownManage = settings?.manage ?? manage;
  const shownKey = status?.running
    ? settings?.authRequired && activeKey?.managerUrl === status.managerUrl ? activeKey?.value ?? "" : ""
    : key;

  async function start(event: FormEvent) {
    event.preventDefault();
    if (!ready) return;
    await act(async () => {
      const next = await invoke<HostStatus>("start_service", { options: {
        network: capabilities.openManager ? network : true,
        port: Number(port), uploads, manage, key: key.trim() ? key : null,
      } });
      if (mounted.current) {
        setActiveKey(key.trim() ? { managerUrl: next.managerUrl, value: key } : null);
        if (next.running) {
          focusAfterChange.current = "stop";
          if (next.activeSettings) setPort(String(next.activeSettings.port));
        }
        setStatus(next); setShowKey(false);
      }
    });
  }

  return <>
    <Header product={product} onBrandActivate={activateBrand} touchFriendly={privateStorage} />
    <main className={`host-main${privateStorage ? " host-touch" : ""}`}>
      <div className="host-heading"><h2>{privateStorage ? t("Share files") : t("Share a folder")}</h2><p>{privateStorage
        ? t("Use this app’s storage to share files with another device on your local network.")
        : t("Choose the files this device makes available, then open the file manager or connect from another device.")}</p></div>
      {capabilities.foregroundOnly && <p className="notice" role="note">{t("Keep this app on screen. Sharing stops when it goes into the background. Return here and start sharing again.")}</p>}
      {capabilities.backgroundSharing && <p className="host-lifetime" role="note">{t(status?.running ? "Background sharing is active. Use Stop sharing or the notification to stop." : "You can switch to another app while sharing. Android may stop long-running sessions.")}</p>}
      <p className="visually-hidden" role="status" aria-live="polite" aria-atomic="true">{status ? status.running ? t("Sharing is active.") : t("Sharing is stopped.") : ""}</p>
      {error && <p className="notice error" role="alert">{renderMessage(error)}</p>}
      {!status ? <>{error || busy ? <button ref={retryControl} type="button" className="button button-secondary" disabled={busy} onClick={(event) => void retry(event.currentTarget)}>{busy ? t("Connecting…") : t("Try again")}</button>
        : <p role="status">{t("Connecting to native controls…")}</p>}</> : <div className="host-layout">
        <aside className="host-connection" data-compact={privateStorage && !status.running || undefined} aria-labelledby="connection-title"><h3 id="connection-title">{status.running ? t("Sharing is active") : t("Ready when you are")}</h3>
          {status.running ? <><p>{capabilities.openManager ? t("Open the file manager on this device to browse and transfer files.") : t("Open a local network address on another device to upload, browse and manage files.")}</p>
            {capabilities.openManager && <button className="button button-primary" disabled={busy} onClick={() => void act(async () => { await invoke("open_manager"); })}>{t("Open file manager")}</button>}
            <SharingAddresses key={status.managerUrl} localAddress={capabilities.foregroundOnly ? null : status.managerUrl} addresses={status.addresses} nativeClipboard={!!capabilities.backgroundSharing} allowOpen={!capabilities.foregroundOnly} />
            <p className="muted">{capabilities.openManager ? t("Share a local network address and the access key with the person connecting. Closing the file manager stops sharing.") : capabilities.foregroundOnly ? t("Share the address and any access key with the person connecting. Keep this app on screen while transferring.") : t("Background sharing is active. Use Stop sharing or the notification to stop.")}</p>
          </> : !privateStorage && <p>{t("Select a folder and start sharing. Files stay on this device.")}</p>}
        </aside>
        <form className="host-settings" onSubmit={start}>
          <section className="host-section" aria-labelledby="host-folder-title"><h3 id="host-folder-title">{privateStorage ? t("App storage") : t("Shared folder")}</h3>
            <p className="host-root">{privateStorage ? t("Files uploaded here stay in this app. Uninstalling removes them.") : status.root ?? t("No folder selected")}</p>
            {capabilities.chooseFolder && <button ref={folderControl} type="button" className="button button-secondary" disabled={busy || status.running} onClick={() => void change("choose_folder")}><FolderOpen size={18} aria-hidden="true" />{t("Choose folder")}</button>}
            {status.running && <p className="muted">{capabilities.chooseFolder ? t("Stop sharing to change the folder or access settings.") : t("Stop sharing to change access settings.")}</p>}
          </section>
          <fieldset className="host-section host-options" disabled={busy || status.running}><legend>{t("Access settings")}</legend>
            {status.running && !settings ? <p className="muted">{t("Active settings are unavailable. Stop sharing to configure a new session.")}</p> : <>
            {capabilities.openManager && <>
              <label className="checkbox-field"><input type="checkbox" checked={shownNetwork} onChange={(event) => setNetwork(event.target.checked)} />{t("Share on the local network")}</label>
              <p className="muted">{shownNetwork ? t("Other devices can connect using this device’s local network address.") : t("Only browsers on this device can connect.")}</p>
            </>}
            <label className="field host-port">{t("Port")}<input type="number" min="0" max="65535" step="1" required value={shownPort} onChange={(event) => setPort(event.target.value)} /></label>
            <p className="muted">{t("Use 0 to choose an available port.")}</p>
            <div className="host-permissions"><label className="checkbox-field"><input type="checkbox" checked={shownUploads} onChange={(event) => setUploads(event.target.checked)} />{t("Allow uploads")}</label>
              <label className="checkbox-field"><input type="checkbox" checked={shownManage} onChange={(event) => setManage(event.target.checked)} />{t("Allow file management")}</label></div>
            </>}
          </fieldset>
          <section className="host-section" aria-labelledby="host-key-title"><h3 id="host-key-title">{t("Access key")}</h3>
            <p className="muted">{t("Optional for uploads and file management. Deleting files requires an access key.")}</p>
            {settings?.authRequired && !shownKey && <p className="muted">{t("An access key is configured on this device. Stop sharing to enter or generate a new key.")}</p>}
            {settings && !settings.authRequired && <p className="muted">{t("No access key is set for this sharing session.")}</p>}
            <div className="host-key-row"><label className="field"><span className="visually-hidden">{t("Access key")}</span><input type={showKey ? "text" : "password"} autoComplete="off" value={shownKey} disabled={busy} readOnly={status.running} onChange={(event) => setKey(event.target.value)} /></label>
              <button type="button" className="icon-button" aria-label={showKey ? t("Hide access key") : t("Show access key")} aria-pressed={showKey} disabled={busy || (status.running && !shownKey)} onClick={() => setShowKey((value) => !value)}>{showKey ? <EyeOff size={18} aria-hidden="true" /> : <Eye size={18} aria-hidden="true" />}</button></div>
            <button type="button" className="button button-secondary" disabled={busy || status.running} onClick={() => void act(async () => { const next = await invoke<string>("create_access_key"); if (mounted.current) setKey(next); })}>{t("Generate access key")}</button>
          </section>
          <div className="form-actions">{status.running
            ? <button key="stop" ref={stopControl} type="button" className="button button-secondary" disabled={busy} onClick={() => void change("stop_service")}><Square size={16} aria-hidden="true" />{busy ? t("Working…") : t("Stop sharing")}</button>
            : <button key="start" ref={startControl} type="submit" className="button button-primary" disabled={busy || !ready}><Play size={17} aria-hidden="true" />{busy ? t("Working…") : t("Start sharing")}</button>}
          </div>
        </form>
      </div>}
      {diagnosticsOpen && <Suspense fallback={<p role="status">{t("Loading local diagnostics…")}</p>}><DiagnosticPanel serviceRunning={!!status?.running} onClose={closeDiagnostics} /></Suspense>}
    </main>
    <footer className="app-footer"><span><Wordmark name={product.name} /> {product.version}</span><span>{t("Local file sharing")}</span></footer>
  </>;
}
