import qrcode from "qrcode-generator";
import { useEffect, useMemo, useRef, useState } from "react";
import { useI18n } from "@/i18n/provider";

// Byte-mode text is UTF-8, including CJK and emoji.
qrcode.stringToBytes = text => Array.from(new TextEncoder().encode(text));

function svgCode(text: string, style: string, foreground: string, background: string) {
  const code = qrcode(0, "M"); code.addData(text, "Byte"); code.make();
  const count = code.getModuleCount(), size = count + 8;
  const fg = /^#[0-9a-f]{6}$/i.test(foreground) ? foreground : "#000000";
  const bg = /^#[0-9a-f]{6}$/i.test(background) ? background : "#ffffff";
  let cells = "";
  for (let y = 0; y < count; y++) for (let x = 0; x < count; x++) if (code.isDark(y, x)) {
    const finder = x < 8 && y < 8 || x >= count - 8 && y < 8 || x < 8 && y >= count - 8;
    cells += style === "dots" && !finder ? '<circle cx="' + (x + 4.5) + '" cy="' + (y + 4.5) + '" r=".5"/>'
      : '<rect x="' + (x + 4) + '" y="' + (y + 4) + '" width="1" height="1" rx="' + (style === "rounded" && !finder ? '.2' : '0') + '"/>';
  }
  return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ' + size + ' ' + size + '" width="512" height="512"><rect width="100%" height="100%" fill="' + bg + '"/><g fill="' + fg + '">' + cells + '</g></svg>';
}
function QrRow({ style, foreground, background, readable, id, focus, remove, canRemove }: { id: number; focus: boolean; remove: () => void; canRemove: boolean; style: string; foreground: string; background: string; readable: boolean }) {
  const { t } = useI18n();
  const input = useRef<HTMLTextAreaElement>(null);
  useEffect(() => { if (focus) input.current?.focus(); }, [focus]);
  const [draft, setDraft] = useState(""); const [text, setText] = useState("");
  const oversized = new TextEncoder().encode(draft).length > 1024;
  const svg = useMemo(() => text && readable ? svgCode(text, style, foreground, background) : "", [text, style, foreground, background, readable]);
  return <section className="qr-tool-row" aria-label={t("QR code {0}", id + 1)}><h3>{t("QR code {0}", id + 1)}</h3>
    <label className="field">{t("Text or URL")}<textarea ref={input} aria-label={t("Text or URL")} rows={3} value={draft} onChange={event => setDraft(event.target.value)} maxLength={1024} /></label>
    {oversized && <p role="alert">{t("QR text exceeds 1 KiB")}</p>}
    <button type="button" className="button button-primary" disabled={!draft || oversized || !readable} onClick={() => setText(draft)}>{t("Generate QR code")}</button>
    <button type="button" className="button button-secondary" disabled={!canRemove} aria-label={t("Remove QR code {0}", id + 1)} onClick={remove}>{t("Remove")}</button>
    {svg && <><div className="tool-qr" role="img" aria-label={t("QR code for {0}", text)} dangerouslySetInnerHTML={{ __html: svg }} /><a className="button button-secondary" download="qr-code.svg" href={"data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg)}>{t("Save SVG")}</a></>}
  </section>;
}
function luminance(hex: string) {
  const channels = [1,3,5].map(offset => parseInt(hex.slice(offset, offset + 2), 16) / 255).map(value => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
  return channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722;
}
export function QrTools() {
  const { t } = useI18n();
  const add = useRef<HTMLButtonElement>(null);
  const nextId = useRef(1); const [focusId, setFocusId] = useState<number | null>(null);
  const [rows, setRows] = useState([0]); const [style, setStyle] = useState("square");
  const [foreground, setForeground] = useState("#000000"), [background, setBackground] = useState("#ffffff");
  const readable = (luminance(background) + 0.05) / (luminance(foreground) + 0.05) >= 4.5;
  return <section aria-label={t("QR generator")}>
    <details className="qr-options"><summary>{t("QR appearance")}</summary><label>{t("Style")}<select aria-label={t("Style")} value={style} onChange={event => setStyle(event.target.value)}><option value="square">{t("Square")}</option><option value="rounded">{t("Rounded")}</option><option value="dots">{t("Dots")}</option></select></label><label>{t("Foreground")}<input aria-label={t("Foreground")} type="color" value={foreground} onChange={event => setForeground(event.target.value)} /></label><label>{t("Background")}<input aria-label={t("Background")} type="color" value={background} onChange={event => setBackground(event.target.value)} /></label></details>
    {!readable && <p role="alert">{t("Use a darker foreground and a lighter background.")}</p>}
    <div className="qr-tool-rows">{rows.map(id => <QrRow key={id} id={id} focus={focusId === id} canRemove={rows.length > 1} remove={() => { setRows(value => value.filter(row => row !== id)); setFocusId(null); add.current?.focus(); }} style={style} foreground={foreground} background={background} readable={readable} />)}</div>
    <button ref={add} type="button" className="button button-secondary" disabled={rows.length >= 8} onClick={() => { const id = nextId.current++; setRows(value => [...value, id]); setFocusId(id); }}>{t("Add QR code")}</button>
  </section>;
}
