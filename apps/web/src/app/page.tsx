"use client";

import { useI18n } from "@/i18n/provider";

import { useCallback, useEffect, useState, type ComponentType } from "react";
import FileManager from "@/ui/file-manager";
import Startup from "@/ui/startup";
import productDefaults from "@/generated/product.json";
import type { Product } from "@/lib/contracts";

export default function Page() {
  const { t } = useI18n();
  const [native, setNative] = useState<boolean | null>(null);
  const [NativeHost, setNativeHost] = useState<ComponentType<{ onReady?: () => void }> | null>(null);
  const [hostLoadError, setHostLoadError] = useState(false);
  const [ready, setReady] = useState(false);
  const [openingProduct, setOpeningProduct] = useState<Product>(productDefaults);
  const finishOpening = useCallback((product?: Product) => {
    if (product) setOpeningProduct(product);
    setReady(true);
  }, []);
  useEffect(() => {
    let active = true;
    const url = new URL(window.location.href);
    const internal = url.protocol === "tauri:" || url.hostname === "tauri.localhost";
    const development = url.protocol === "http:" && url.hostname === "localhost" && url.port === "3100"
      && "__TAURI_INTERNALS__" in window;
    setNative(internal || development);
    if (internal || development) {
      void import("@/ui/native-host").then(module => {
        if (active) setNativeHost(() => module.default);
      }).catch(() => {
        if (active) { setHostLoadError(true); setReady(true); }
      });
    }
    return () => { active = false; };
  }, []);
  return <>
    <Startup ready={ready} name={openingProduct.name} />
    {native === null ? <main className="connection-state" aria-busy="true"><h2>{t("Opening…")}</h2></main>
      : native ? hostLoadError ? <main className="connection-state"><h2>{t("Cannot connect")}</h2><button className="button button-primary" onClick={() => window.location.reload()}>{t("Try again")}</button></main>
        : NativeHost ? <NativeHost onReady={finishOpening} />
        : <main className="connection-state" aria-busy="true"><h2>{t("Opening…")}</h2></main>
        : <FileManager onReady={finishOpening} />}
  </>;
}
