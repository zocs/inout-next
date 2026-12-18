"use client";
import { createContext, useCallback, useContext, useEffect, useLayoutEffect, useMemo, useState, type ReactNode } from "react";
import { readPreference, savePreference } from "@/i18n/preferences";
export const themes = ["evergreen", "tangerine", "ocean", "berry"] as const;
export type Theme = typeof themes[number];
const themeKey = "share-ui.theme";
const isTheme = (value: unknown): value is Theme => themes.some(theme => theme === value);
const ThemeContext = createContext<{ theme: Theme; setTheme: (value: Theme) => void } | null>(null);
export function ThemeProvider({ children }: { children: ReactNode }) {
  const [theme, updateTheme] = useState<Theme>("evergreen");
  useEffect(() => {
    updateTheme(readPreference(themeKey, isTheme, "evergreen"));
    return () => { delete document.documentElement.dataset.themeSwitching; };
  }, []);
  useLayoutEffect(() => {
    const root = document.documentElement;
    root.dataset.theme = theme;
    let first = 0, second = 0;
    if (root.hasAttribute("data-theme-switching")) {
      first = requestAnimationFrame(() => { second = requestAnimationFrame(() => { delete root.dataset.themeSwitching; }); });
    }
    return () => { cancelAnimationFrame(first); cancelAnimationFrame(second); };
  }, [theme]);
  const setTheme = useCallback((value: Theme) => {
    if (!isTheme(value)) return;
    savePreference(themeKey, value);
    if (theme === value) return;
    // Change the palette once, without interpolating every button background.
    // Ordinary hover/press transitions return after the new palette is painted.
    document.documentElement.dataset.themeSwitching = "";
    updateTheme(value);
  }, [theme]);
  const state = useMemo(() => ({ theme, setTheme }), [theme, setTheme]);
  return <ThemeContext.Provider value={state}>{children}</ThemeContext.Provider>;
}
export function useTheme() { const state = useContext(ThemeContext); if (!state) throw new Error("Missing ThemeProvider"); return state; }
