import { useI18n } from "@/i18n/provider";
import type { FeatureModule } from "@/ui/modules";
export { ToolsPanel } from "./panel";
export const toolsModule: FeatureModule = {
  id: "tools", requires: [], enabled: () => true,
  Toolbar: function ToolsLink({runtime}) { const { t } = useI18n(); const url = new URL(window.location.href); if (runtime.context.ports?.tools !== null && runtime.context.ports?.tools !== undefined) url.port = String(runtime.context.ports.tools); url.pathname = "/"; url.search = "view=tools"; return <a className="button button-secondary" href={url.href}>{t("Tools")}</a>; },
};
