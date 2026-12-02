import { useEffect, useState, type ComponentType } from "react";
import { useI18n } from "@/i18n/provider";

interface PanelProps {
  serviceRunning: boolean;
  onClose: () => void;
}

export default function DiagnosticLoader(props: PanelProps) {
  const { t } = useI18n();
  const [Panel, setPanel] = useState<ComponentType<PanelProps> | null>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    void import("./panel").then(module => {
      if (active) setPanel(() => module.default);
    }).catch(() => { if (active) setFailed(true); });
    return () => { active = false; };
  }, []);

  return Panel ? <Panel {...props} /> : <div>
    <p role={failed ? "alert" : "status"}>{t(failed ? "Could not load local diagnostics." : "Loading local diagnostics…")}</p>
    <button type="button" className="button button-secondary" onClick={props.onClose}>{t("Close diagnostics")}</button>
  </div>;
}
