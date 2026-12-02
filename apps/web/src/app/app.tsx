import { I18nProvider } from "@/i18n/provider";
import { ThemeProvider } from "@/ui/theme";
import Page from "./page";

// Build-time rendering and browser hydration share the initial component tree.
export default function App() {
  return <ThemeProvider><I18nProvider><Page /></I18nProvider></ThemeProvider>;
}
