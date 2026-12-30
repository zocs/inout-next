"use client";
import { useI18n } from "@/i18n/provider";
import type { LocalePreference } from "@/i18n/preferences";
import { themes, useTheme, type Theme } from "./theme";
import { Check, Settings2, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
const themeNames = { evergreen: "Slate", tangerine: "Tangerine", ocean: "Ocean", berry: "Berry" } as const;

function CompactPreferences() {
  const { preference, setPreference, t } = useI18n();
  const { theme, setTheme } = useTheme();
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => { if (open) dialog.current?.showModal(); }, [open]);
  function close() { dialog.current?.close(); setOpen(false); trigger.current?.focus(); }
  const languages: { value: LocalePreference; label: string }[] = [
    { value: "system", label: t("System") }, { value: "en", label: "English" },
    { value: "zh-Hans", label: "简体中文" }, { value: "zh-Hant", label: "繁體中文" },
  ];
  const colors = { evergreen: "#3a5bc7", tangerine: "#94481c", ocean: "#235f83", berry: "#7d365d" };
  return <div className="compact-preferences">
    <button ref={trigger} type="button" className="header-settings" aria-label={t("Settings")} aria-haspopup="dialog" onClick={() => setOpen(true)}><Settings2 size={20} aria-hidden="true" /></button>
    {open && <dialog ref={dialog} className="preferences-dialog" aria-labelledby="preferences-title" onCancel={event => { event.preventDefault(); close(); }}>
      <div className="preferences-dialog-heading"><h2 id="preferences-title">{t("Settings")}</h2><button type="button" className="icon-button" aria-label={t("Close")} onClick={close}><X size={20} aria-hidden="true" /></button></div>
      <fieldset className="preferences-group"><legend>{t("Language")}</legend><div className="preferences-choices">{languages.map(option => <button key={option.value} type="button" className="preference-choice" data-preference={option.value} aria-pressed={preference === option.value} onClick={() => setPreference(option.value)}>{option.label}{preference === option.value && <Check size={17} aria-hidden="true" />}</button>)}</div></fieldset>
      <fieldset className="preferences-group"><legend>{t("Theme")}</legend><div className="preferences-choices">{themes.map(value => <button key={value} type="button" className="preference-choice" data-preference={value} aria-pressed={theme === value} onClick={() => setTheme(value)}><span className="preference-swatch" style={{ background: colors[value] }} aria-hidden="true" />{t(themeNames[value])}{theme === value && <Check size={17} aria-hidden="true" />}</button>)}</div></fieldset>
    </dialog>}
  </div>;
}

export function Preferences({ compact = false }: { compact?: boolean }) {
  const { preference, setPreference, t } = useI18n(); const { theme, setTheme } = useTheme();
  if (compact) return <CompactPreferences />;
  return <div className="preferences">
    <label>{t("Language")}<select aria-label={t("Language")} value={preference} onChange={event => setPreference(event.target.value as LocalePreference)}>
      <option value="system">{t("System")}</option><option value="en">English</option><option value="zh-Hans">简体中文</option><option value="zh-Hant">繁體中文</option>
    </select></label>
    <label>{t("Theme")}<select aria-label={t("Theme")} value={theme} onChange={event => setTheme(event.target.value as Theme)}>{themes.map(value => <option key={value} value={value}>{t(themeNames[value])}</option>)}</select></label>
  </div>;
}

export function SettingsPreferences() {
  const { preference, setPreference, t } = useI18n();
  const { theme, setTheme } = useTheme();
  const languages: { value: LocalePreference; label: string }[] = [
    { value: "system", label: t("System") }, { value: "en", label: "English" },
    { value: "zh-Hans", label: "简体中文" }, { value: "zh-Hant", label: "繁體中文" },
  ];
  return <div className="settings-preferences">
    <fieldset className="preferences-group"><legend>{t("Language")}</legend><div className="preferences-choices">{languages.map(option => <button key={option.value} data-preference={option.value} type="button" className="preference-choice" aria-pressed={preference === option.value} onClick={() => setPreference(option.value)}>{option.label}{preference === option.value && <Check size={17} aria-hidden="true" />}</button>)}</div></fieldset>
    <fieldset className="preferences-group"><legend>{t("Theme")}</legend><div className="preferences-choices">{themes.map(value => <button key={value} data-preference={value} type="button" className="preference-choice" aria-pressed={theme === value} onClick={() => setTheme(value)}>{t(themeNames[value])}{theme === value && <Check size={17} aria-hidden="true" />}</button>)}</div></fieldset>
  </div>;
}
