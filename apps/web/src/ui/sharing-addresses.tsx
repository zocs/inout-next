"use client";

import qrcode from "qrcode-generator";
import { Check, ChevronDown, Copy, ExternalLink, Maximize2, QrCode, X } from "lucide-react";
import { memo, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useI18n } from "@/i18n/provider";
import { describe, type PresentationMessage } from "@/i18n/catalog";

function networkAddress(address: string) {
  try {
    const url = new URL(address);
    return url.protocol === "http:" && !url.username && !url.password
      && !["localhost", "[::1]", "[::]", "0.0.0.0"].includes(url.hostname)
      && !url.hostname.startsWith("127.");
  } catch { return false; }
}

export const AddressQr = memo(function AddressQr({ address }: { address: string }) {
  const { t } = useI18n();
  const matrix = useMemo(() => {
    const code = qrcode(0, "M");
    code.addData(address, "Byte");
    code.make();
    const count = code.getModuleCount();
    let path = "";
    for (let y = 0; y < count; y++) for (let x = 0; x < count; x++)
      if (code.isDark(y, x)) path += `M${x + 4} ${y + 4}h1v1h-1z`;
    return { count: count + 8, path };
  }, [address]);
  return <figure className="host-qr">
    <svg role="img" aria-label={t("QR code for {0}", address)} data-qr-size={matrix.count}
      viewBox={`0 0 ${matrix.count} ${matrix.count}`} shapeRendering="crispEdges">
      <rect width={matrix.count} height={matrix.count} fill="white" />
      <path d={matrix.path} fill="black" />
    </svg>
  </figure>;
});

function EnlargedQr({ address, close }: { address: string; close: () => void }) {
  const { t } = useI18n();
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => { dialog.current?.showModal(); }, []);
  function dismiss() { dialog.current?.close(); close(); }
  return <dialog ref={dialog} className="host-qr-dialog" aria-labelledby="qr-dialog-title"
    onCancel={event => { event.preventDefault(); dismiss(); }}>
    <div className="preferences-dialog-heading"><h2 id="qr-dialog-title">{t("Scan to connect")}</h2>
      <button type="button" className="icon-button" aria-label={t("Close")} onClick={dismiss}><X size={20} aria-hidden="true" /></button></div>
    <AddressQr address={address} /><p className="host-address-text" translate="no">{address}</p>
  </dialog>;
}

export const SharingAddresses = memo(function SharingAddresses({ localAddress, addresses, nativeClipboard, allowOpen, toolsEnabled, toolsPort }: {
  localAddress: string | null; addresses: string[]; nativeClipboard: boolean; allowOpen: boolean; toolsEnabled?: boolean; toolsPort?: number;
}) {
  const { t, renderMessage } = useI18n();
  const [message, setMessage] = useState<PresentationMessage>("");
  const [chosen, setChosen] = useState<string | null>(null);
  const [enlarged, setEnlarged] = useState<string | null>(null);
  const enlargeControl = useRef<HTMLButtonElement>(null);
  const candidates = [...new Set(addresses.filter(networkAddress))];
  // Lock the first displayed address too: enumeration changes must not silently
  // change a QR another device is about to scan. Forget invalid selections.
  const qrAddress = chosen && candidates.includes(chosen) ? chosen : candidates[0] ?? null;
  useEffect(() => { if (chosen !== qrAddress) setChosen(qrAddress); }, [chosen, qrAddress]);

  const qrOrigin = useRef<HTMLButtonElement | null>(null);
  function toolsUrl(address: string) { const url = new URL(address); if (toolsPort !== undefined) url.port = String(toolsPort); url.pathname = "/"; url.search = "view=tools"; return url.href; }
  function showQr(address: string, origin: HTMLButtonElement) { qrOrigin.current = origin; setEnlarged(address); }
  function closeQr() { setEnlarged(null); qrOrigin.current?.focus(); }
  useEffect(() => { if (enlarged && !addresses.includes(enlarged) && enlarged !== localAddress) setEnlarged(null); }, [enlarged, addresses, localAddress]);

  async function copy(address: string) {
    try {
      if (nativeClipboard) await invoke("copy_address", { address });
      else if (navigator.clipboard?.writeText) await navigator.clipboard.writeText(address);
      else {
        const origin = document.activeElement instanceof HTMLElement ? document.activeElement : null;
        const field = document.createElement("textarea");
        field.value = address; field.style.position = "fixed"; field.style.opacity = "0";
        document.body.append(field);
        try { field.select(); if (!document.execCommand("copy")) throw new Error("copy"); }
        finally { field.remove(); if (origin?.isConnected) origin.focus(); }
      }
      setMessage(describe("Address copied"));
    } catch { setMessage(describe("Could not copy. Select the address to copy it manually.")); }
  }

  function row(address: string, compact = false) {
    const label = compact ? new URL(address).host : address;
    return <div className="host-address-row">
      {allowOpen ? <a href={address} title={address} translate="no" aria-label={t("Open {0}", address)} onClick={event => {
        event.preventDefault();
        void invoke("open_address", { address }).catch(() => setMessage(describe("Could not open the browser. Copy the address instead.")));
      }}>{label}<ExternalLink size={15} aria-hidden="true" /></a> : <span className="host-address-text" title={address} translate="no">{label}</span>}
      <button className="icon-button" type="button" aria-label={t("Show QR code for {0}", address)} aria-haspopup="dialog" onClick={event => showQr(address, event.currentTarget)}><QrCode size={18} aria-hidden="true" /></button>
      <button className="icon-button" type="button" aria-label={t("Copy address {0}", address)} onClick={() => void copy(address)}><Copy size={18} aria-hidden="true" /></button>
    </div>;
  }

  return <div className="host-sharing-addresses">
    {qrAddress ? <section className="host-primary-address" aria-label={t("Scan to connect")}>
      <div className="host-scan-heading"><h4><QrCode size={20} aria-hidden="true" />{t("Scan to connect")}</h4>
        <button ref={enlargeControl} type="button" className="icon-button" aria-label={t("Enlarge QR code")} aria-haspopup="dialog" onClick={event => showQr(qrAddress, event.currentTarget)}><Maximize2 size={18} aria-hidden="true" /></button></div>
      <AddressQr address={qrAddress} />
      <div className="host-primary-label"><Check size={16} aria-hidden="true" />{t("Primary address")}</div>
      {row(qrAddress, true)}
      {toolsEnabled && <div className="host-tools-address"><span>{t("Tools page")}</span><a href={toolsUrl(qrAddress)} translate="no" onClick={event => { event.preventDefault(); void invoke("open_address", { address: toolsUrl(qrAddress) }).catch(() => setMessage(describe("Could not open the browser. Copy the address instead."))); }}>{toolsUrl(qrAddress)}</a><button type="button" className="icon-button" aria-label={t("Copy tools address")} onClick={() => void copy(toolsUrl(qrAddress))}><Copy size={18} aria-hidden="true" /></button></div>}
    </section> : <p className="host-no-network muted">{t("No local network address is available. To connect another device, start sharing on your local network.")}</p>}
    {(candidates.length > 1 || localAddress) && <details className="host-network-details">
      <summary><span>{t("Network addresses ({0})", candidates.length)}</span><ChevronDown size={18} aria-hidden="true" /></summary>
      <div className="host-network-content">
        {candidates.length > 1 && <>
          <ul className="host-network-list">{candidates.map(address => <li key={address}>
            <span className="host-address-text" translate="no">{address}</span>
            <button type="button" className="icon-button" aria-label={t("Show QR code for {0}", address)} aria-haspopup="dialog" onClick={event => showQr(address, event.currentTarget)}><QrCode size={18} aria-hidden="true" /></button>
            <button type="button" className="button button-secondary host-select-address" aria-label={t("Set {0} as primary address", address)}
              aria-pressed={qrAddress === address} onClick={() => { setChosen(address); setMessage(describe("Primary address changed to {0}", address)); }}>
              {qrAddress === address && <Check size={16} aria-hidden="true" />}{t(qrAddress === address ? "Primary address" : "Use as primary")}
            </button></li>)}</ul></>}
        {localAddress && <dl className="host-addresses"><div><dt>{t("This device")}</dt><dd>{row(localAddress)}</dd></div></dl>}
      </div>
    </details>}
    <p className="host-copy-feedback" role="status" aria-live="polite">{renderMessage(message)}</p>
    {enlarged && <EnlargedQr address={enlarged} close={closeQr} />}
  </div>;
});
