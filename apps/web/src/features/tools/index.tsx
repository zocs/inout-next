import type { FeatureModule } from "@/ui/modules";
export { ToolsPanel } from "./panel";
export const toolsModule: FeatureModule = {
  id: "tools", requires: [], enabled: () => true,
};
