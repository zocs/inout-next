import type { Page } from "@playwright/test";

interface StartOptions {
  network: boolean;
  port: number;
  uploads: boolean;
  manage: boolean;
  key: string | null;
  tools?: boolean;
  toolsPort?: number;
}

interface Status {
  root: string | null;
  selectedFiles?: string[];
  running: boolean;
  managerUrl: string | null;
  addresses: string[];
  activeSettings: {
    network: boolean;
    port: number;
    uploads: boolean;
    manage: boolean;
    authRequired: boolean;
    tools?: boolean;
  toolsPort?: number;
  } | null;
  capabilities: {
    storageKind: "folder" | "app-private";
    chooseFolder: boolean;
    openManager: boolean;
    foregroundOnly: boolean;
    backgroundSharing?: boolean;
  };
}

export const generatedKey = "fixture-native-key-64-characters-for-browser-interface-verification";

// Chromium cannot invoke a native dialog or Tauri IPC. Only this boundary is
// replaced; the exported app and its Rust static server remain real. Keeping
// state outside the document models a service that survives a page reload.
export async function installNativeBoundary(page: Page, managerUrl: string, options: {
  holdInitialStatus?: boolean;
  initialStatusError?: string;
  privateStorage?: boolean;
  backgroundSharing?: boolean;
  androidFolders?: boolean;
  initialDownloads?: boolean;
} = {}) {
  const state: Status = {
    root: options.initialDownloads ? "/users/example/Downloads" : options.privateStorage || options.androidFolders ? "/app-private/files/shared" : null,
    running: false, managerUrl: null, addresses: [], activeSettings: null,
    capabilities: options.androidFolders
      ? { storageKind: "folder", chooseFolder: true, openManager: false, foregroundOnly: false, backgroundSharing: true }
      : options.privateStorage
      ? { storageKind: "app-private", chooseFolder: false, openManager: false, foregroundOnly: options.backgroundSharing === false, backgroundSharing: options.backgroundSharing !== false }
      : { storageKind: "folder", chooseFolder: true, openManager: true, foregroundOnly: false },
  };
  const activity = { access: [] as { id: number; time_ms: number; peer: string; method: string; route: string; status: number }[], transfers: { active: 0, records: [] as { id: number; kind: string; path: string; bytes: number; total: number; state: string; started_ms: number }[] } };
  let background = false;
  let shared = { text: "", revision: 0, updated_ms: 0 };
  const calls: { command: string; args: unknown }[] = [];
  const diagnostic = { enabled: false, running: false, bufferKib: 128, defaultBufferKib: 128, probeState: "idle", result: null as null | {bytes:number;durationMs:number;mibPerSecond:number;bufferKib:number;connections:number} };
  let applyReply: (() => void) | undefined;
  const completedReplies = new Map<string, (() => void)[]>();
  const statusReplies: (() => void)[] = [];
  const hostStatusReplies: (() => void)[] = [];
  let releaseInitialStatus: (() => void) | undefined;
  const initialStatus = options.holdInitialStatus ? new Promise<void>((resolve) => { releaseInitialStatus = resolve; }) : undefined;
  let firstStatus = true;
  const boundary = {
    state, calls, activity,
    commandErrors: new Map<string, string>(),
    holdCompletedReplies: new Set<string>(),
    completedReplyCount: (command: string) => completedReplies.get(command)?.length ?? 0,
    releaseCompletedReply: (command: string) => completedReplies.get(command)?.shift()?.(),
    releaseInitialStatus: () => releaseInitialStatus?.(),
    holdHostStatus: false,
    releaseHostStatus: () => { for (const reply of hostStatusReplies.splice(0)) reply(); },
    holdBufferApply: false,
    holdDiagnosticStatus: false,
    releaseApply: () => applyReply?.(),
    releaseStatus: () => { for (const reply of statusReplies.splice(0)) reply(); },
    probeOutcome: "success" as "success" | "error" | "pending",
  };
  let rejectProbe: ((error: Error) => void) | undefined;
  async function nativeInvoke(command: string, args?: { options?: StartOptions; enabled?: boolean; kib?: number; path?: string; connections?: number; address?: string; id?: string; text?: string; expectedRevision?: number }) {
    const commandError = boundary.commandErrors.get(command);
    if (commandError) throw new Error(commandError);
    switch (command) {
      case "sharing_problem": return null;
      case "common_folders": return state.capabilities.chooseFolder ? [{ id: "downloads", path: "/users/example/Downloads" }, { id: "pictures", path: "/users/example/Pictures" }, { id: "documents", path: "/users/example/Documents" }] : [];
      case "host_activity": return structuredClone(activity);
      case "tools_status":
        if (!state.running || !state.activeSettings?.tools) throw new Error("Tools unavailable");
        return structuredClone(shared);
      case "publish_shared_text":
        if (!state.running || !state.activeSettings?.tools || args?.expectedRevision !== shared.revision) throw new Error("Tools unavailable");
        shared = { text: args.text ?? "", revision: shared.revision + 1, updated_ms: Date.now() }; return structuredClone(shared);
      case "set_native_locale": return null;
      case "background_mode": return state.capabilities.openManager ? background : null;
      case "set_background_mode": background = !!args?.enabled; return null;
      case "select_common_folder":
        if (state.running || !state.capabilities.chooseFolder || !["downloads", "pictures", "documents"].includes(args?.id ?? "")) throw new Error("Invalid shortcut");
        state.selectedFiles = [];
        state.root = "/users/example/" + ({ downloads: "Downloads", pictures: "Pictures", documents: "Documents" }[args!.id!]);
        break;
      case "diagnostic_status": {
        const snapshot = structuredClone(diagnostic);
        if (boundary.holdDiagnosticStatus) await new Promise<void>((resolve) => statusReplies.push(resolve));
        return snapshot;
      }
      case "set_diagnostic_mode":
        if (args?.enabled && !state.running) throw new Error("Start sharing first");
        diagnostic.enabled = !!args?.enabled;
        if (!diagnostic.enabled) { diagnostic.bufferKib = 128; diagnostic.result = null; rejectProbe?.(new Error("Local test canceled")); }
        return structuredClone(diagnostic);
      case "set_download_buffer":
        if (!diagnostic.enabled || diagnostic.running || !args?.kib || args.kib < 16 || args.kib > 128 || args.kib % 16) throw new Error("Invalid diagnostic buffer");
        if (boundary.holdBufferApply) await new Promise<void>((resolve) => { applyReply = resolve; });
        diagnostic.bufferKib = args.kib;
        return structuredClone(diagnostic);
      case "reset_diagnostic_settings":
        if (!diagnostic.enabled || diagnostic.running) throw new Error("Diagnostic settings are unavailable");
        diagnostic.bufferKib = 128;
        return structuredClone(diagnostic);
      case "cancel_diagnostic_test":
        rejectProbe?.(new Error("Local test canceled"));
        return structuredClone(diagnostic);
      case "run_diagnostic_test": {
        if (!diagnostic.enabled || diagnostic.running || !args?.path || ![1,2,4,8].includes(args.connections ?? 0)) throw new Error("Invalid diagnostic test");
        diagnostic.running = true; diagnostic.probeState = "running"; diagnostic.result = null;
        try {
          if (boundary.probeOutcome === "pending") await new Promise((_,reject) => { rejectProbe = reject; });
          if (boundary.probeOutcome === "error") throw new Error("Shared file is unavailable");
          diagnostic.result = { bytes: 10485760, durationMs: 1000, mibPerSecond: 10, bufferKib: diagnostic.bufferKib, connections: args.connections! };
          return structuredClone(diagnostic.result);
        } finally { diagnostic.running = false; diagnostic.probeState = "idle"; rejectProbe = undefined; }
      }
      case "host_status":
        if (firstStatus) {
          firstStatus = false;
          await initialStatus;
          if (options.initialStatusError) throw new Error(options.initialStatusError);
        }
        if (boundary.holdHostStatus) await new Promise<void>((resolve) => hostStatusReplies.push(resolve));
        break;
      case "choose_files": state.root = "/users/example"; state.selectedFiles = ["selected.txt"]; break;
      case "choose_folder":
        state.selectedFiles = [];
        if (args && Object.keys(args).length) throw new Error("Folder selection accepts no path from JavaScript");
        state.root = "/folder-from-native-dialog";
        break;
      case "create_access_key": return generatedKey;
      case "start_service": {
        const options = args?.options;
        if (!state.root || !options || state.running) throw new Error("Invalid native start transition");
        if (options.key !== null && !options.key.trim()) throw new Error("The access key must not be blank");
        const port = options.port === 0 ? 49321 : options.port;
        state.running = true;
        state.managerUrl = managerUrl;
        state.addresses = options.network ? [`http://192.168.1.20:${port}`] : [];
        state.activeSettings = { network: options.network, port, uploads: options.uploads,
          manage: options.manage, authRequired: options.key !== null, ...(options.tools ? {tools: true, toolsPort: options.toolsPort ?? 7200} : {}) };
        break;
      }
      case "stop_service":
        diagnostic.enabled = false; diagnostic.bufferKib = 128; diagnostic.result = null; rejectProbe?.(new Error("Local test canceled"));
        state.running = false;
        state.managerUrl = null;
        state.addresses = [];
        state.activeSettings = null;
        break;
      case "open_manager": return null;
      case "open_address":
      case "copy_address":
        if (!state.running || !(state.managerUrl === args?.address || state.addresses.includes(args?.address ?? "") || state.activeSettings?.tools && state.addresses.some(base => (() => { const url = new URL(base); url.port = String(state.activeSettings?.toolsPort ?? 7200); return url.origin + "/?view=tools" === args?.address; })()))) throw new Error("Address does not belong to the active session");
        return null;
      default: throw new Error("Unexpected native command: " + command);
    }
    return structuredClone(state);
  }
  async function holdCompletedReply(command: string) {
    if (!boundary.holdCompletedReplies.has(command)) return;
    // The operation and its cleanup have already completed. Only delivery of
    // this immutable IPC outcome waits; Stop still resets the native state.
    await new Promise<void>((resolve) => {
      const replies = completedReplies.get(command) ?? [];
      replies.push(resolve);
      completedReplies.set(command, replies);
    });
  }
  await page.exposeBinding("fixtureNativeInvoke", async (_, command: string, args?: Parameters<typeof nativeInvoke>[1]) => {
    calls.push({ command, args });
    let outcome: unknown;
    try { outcome = await nativeInvoke(command, args); }
    catch (error) { await holdCompletedReply(command); throw error; }
    await holdCompletedReply(command);
    return outcome;
  });
  await page.addInitScript(() => {
    const fixtureWindow = window as unknown as { fixtureNativeInvoke: (command: string, args?: unknown) => Promise<unknown> };
    const delivered: string[] = [];
    Object.assign(window, { fixtureDeliveredReplies: delivered, __TAURI_INTERNALS__: {
      invoke: async (command: string, args?: unknown) => {
        try { return await fixtureWindow.fixtureNativeInvoke(command, args); }
        finally { delivered.push(command); }
      },
    } });
  });
  await page.route("http://tauri.localhost/**", async (route) => {
    const original = new URL(route.request().url());
    const response = await route.fetch({ url: managerUrl + original.pathname + original.search });
    await route.fulfill({ response });
  });
  return boundary;
}
