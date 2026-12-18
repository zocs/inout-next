"use client";

import qrcode from "qrcode-generator";
import { Copy, ExternalLink, QrCode } from "lucide-react";
import { memo, useLayoutEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useI18n } from "@/i18n/provider";

function networkAddress(address: string) {
  try {
    const url = new URL(address);
    return url.protocol === "http:" && !["localhost", "127.0.0.1", "[::1]"].includes(url.hostname);
  } catch { return false; }
}

export const AddressQr = memo(function AddressQr({ address }: { address: string }) {
  const { t } = useI18n();
  const canvas = useRef<HTMLCanvasElement>(null);
  const [vectorFallback, setVectorFallback] = useState(false);
  const matrix = useMemo(() => {
    const code = qrcode(0, "M");
    code.addData(address, "Byte");
    code.make();
    const count = code.getModuleCount();
    const cells = Array.from({ length: count }, (_, y) => Array.from({ length: count }, (_, x) => code.isDark(y, x)));
    return { count: count + 8, cells };
  }, [address]);
  useLayoutEffect(() => {
    const element = canvas.current;
    if (!element) return;
    const scale = Math.ceil(180 * Math.min(3, Math.max(1, window.devicePixelRatio || 1)) / matrix.count);
    element.width = element.height = matrix.count * scale;
    const context = element.getContext("2d", { alpha: false });
    if (!context) { setVectorFallback(true); return; }
    context.fillStyle = "white";
    context.fillRect(0, 0, element.width, element.height);
    context.fillStyle = "black";
    matrix.cells.forEach((row, y) => {
      for (let x = 0; x < row.length; x++) {
        if (!row[x]) continue;
        const first = x;
        while (x + 1 < row.length && row[x + 1]) x++;
        context.fillRect((first + 4) * scale, (y + 4) * scale, (x - first + 1) * scale, scale);
      }
    });
  }, [matrix]);
  const path = vectorFallback ? matrix.cells.flatMap((row, y) => row.map((dark, x) => dark ? `M${x + 4} ${y + 4}h1v1h-1z` : "")).join("") : "";
  return <figure className="host-qr">
    {vectorFallback ? <svg role="img" aria-label={t("QR code for {0}", address)} data-qr-size={matrix.count}
      viewBox={`0 0 ${matrix.count} ${matrix.count}`} shapeRendering="crispEdges">
      <rect width={matrix.count} height={matrix.count} fill="white" />
      <path d={path} fill="black" />
    </svg> : <canvas ref={canvas} role="img" aria-label={t("QR code for {0}", address)} data-qr-size={matrix.count} width={matrix.count} height={matrix.count} />}
    <figcaption>{t("Scan with another device on the same Wi-Fi.")}</figcaption>
  </figure>;
});

export const SharingAddresses = memo(function SharingAddresses({ localAddress, addresses, nativeClipboard, allowOpen }: {
  localAddress: string | null; addresses: string[]; nativeClipboard: boolean; allowOpen: boolean;
}) {
  const { t } = useI18n();
  const [message, setMessage] = useState("");
  const [chosen, setChosen] = useState<string | null>(null);
  const candidates = addresses.filter(networkAddress);
  const qrAddress = chosen && candidates.includes(chosen) ? chosen : candidates[0];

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
      setMessage(t("Address copied"));
    } catch { setMessage(t("Could not copy. Select the address to copy it manually.")); }
  }

  function row(address: string, allowQr: boolean) {
    return <div className="host-address-row">
      {allowOpen ? <a href={address} aria-label={t("Open {0}", address)} onClick={event => {
        event.preventDefault();
        void invoke("open_address", { address }).catch(() => setMessage(t("Could not open the browser. Copy the address instead.")));
      }}>{address}<ExternalLink size={15} aria-hidden="true" /></a> : <span className="host-address-text">{address}</span>}
      <button className="icon-button" type="button" aria-label={t("Copy address {0}", address)} onClick={() => void copy(address)}><Copy size={18} aria-hidden="true" /></button>
      {allowQr && <button className="icon-button" type="button" aria-label={t("Show QR code for {0}", address)} aria-pressed={qrAddress === address} onClick={() => setChosen(address)}><QrCode size={18} aria-hidden="true" /></button>}
    </div>;
  }

  return <div className="host-sharing-addresses">
    <dl className="host-addresses">
      {localAddress && <div><dt>{t("This device")}</dt><dd>{row(localAddress, false)}</dd></div>}
      {addresses.length > 0 && <div><dt>{t("Local network")}</dt><dd><ul>{addresses.map(address => <li key={address}>{row(address, networkAddress(address))}</li>)}</ul></dd></div>}
    </dl>
    {qrAddress ? <AddressQr address={qrAddress} /> : <p className="muted">{t("Connect to Wi-Fi to show an address other devices can scan.")}</p>}
    <p className="host-copy-feedback" role="status" aria-live="polite">{message}</p>
  </div>;
});
