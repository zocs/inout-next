"use client";

import { ArrowUp } from "lucide-react";
import { useEffect, useState, type RefObject } from "react";
import { useI18n } from "@/i18n/provider";

export function BackToTop({ destination }: { destination: RefObject<HTMLHeadingElement | null> }) {
  const { t } = useI18n();
  const [visible, setVisible] = useState(false);
  useEffect(() => {
    const observe = () => setVisible(window.scrollY >= Math.min(480, window.innerHeight));
    observe();
    window.addEventListener("scroll", observe, { passive: true });
    window.addEventListener("resize", observe);
    return () => {
      window.removeEventListener("scroll", observe);
      window.removeEventListener("resize", observe);
    };
  }, []);
  if (!visible) return null;
  return <button type="button" className="back-to-top" aria-label={t("Back to top")} title={t("Back to top")} onClick={() => {
    if (document.querySelector("dialog[open]")) return;
    destination.current?.focus({ preventScroll: true });
    window.scrollTo({ top: 0, behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "instant" : "smooth" });
  }}><ArrowUp size={18} aria-hidden="true" /><span>TOP</span></button>;
}
