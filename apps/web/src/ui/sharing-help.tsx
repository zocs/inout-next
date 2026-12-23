"use client";

import { ChevronDown } from "lucide-react";
import { useI18n } from "@/i18n/provider";

export function SharingHelp({ privateStorage, foregroundOnly, backgroundSharing, openManager }: {
  privateStorage: boolean; foregroundOnly: boolean; backgroundSharing: boolean; openManager: boolean;
}) {
  const { t } = useI18n();
  return <details className="sharing-help">
    <summary>{t("About sharing")}<ChevronDown size={16} aria-hidden="true" /></summary>
    <div className="sharing-help-content">
      <p>{t(privateStorage ? "Files uploaded here stay in this app. Uninstalling removes them." : "Stop sharing to change the folder or access settings.")}</p>
      <p>{t("Optional for uploads and file management. Deleting files requires an access key.")}</p>
      <p>{t("Use 0 to choose an available port.")}</p>
      {foregroundOnly && <p>{t("Keep this app on screen. Sharing stops when it goes into the background. Return here and start sharing again.")}</p>}
      {backgroundSharing && <p>{t("You can switch to another app while sharing. Android may stop long-running sessions.")}</p>}
      {openManager && <p>{t("Share a local network address and the access key with the person connecting. Closing the file manager stops sharing.")}</p>}
    </div>
  </details>;
}
