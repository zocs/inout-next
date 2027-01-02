# Architecture

## Components

| Component | Responsibility |
| --- | --- |
| share-domain | Relative paths, permissions, products and module registry |
| share-storage | Capability providers, containment, staging/publication, resource isolation and owned blocking I/O |
| share-http | Registered API routes, authorization, admission, streaming and observations |
| share-host | Renderer-independent controller/session, policies, endpoints and diagnostic ownership |
| CLI | Configuration and explicit service lifecycle |
| Tauri | Native selection, isolated manager, tray and mobile lifecycle adapters |
| Slint | Native trial widgets, bounded command bridge, preferences and diagnostics |
| egui | Glow Android/desktop client with Apple-oriented presentation and validated preference persistence |
| Vite + React | Static browser manager, module registry and accessible interaction |

HTTP and UI never open user paths directly. Providers implement storage contracts; module availability and permissions are independent.

## Service ownership

Native branch sessions expose bounded private access records and optional shared text snapshots. File selection and shared-text publication are serialized host commands. A pending interruption blocks new selection/publication; text updates require the observed revision. The desktop bridge samples private activity once per second without introducing an HTTP history API.

The host serializes selection/start/stop and exposes snapshots without keys. Checked live permission updates use a policy revision. New admissions use accepted policy; admitted work retains its starting policy. Stop owns request cancellation, provider cleanup, diagnostics and listener release.

Transfer receipts and private access observations are bounded process-local records. Stop retains the last snapshot; a new session resets it. No durable resume/history protocol is implemented.

The egui trial temporarily imports renderer-free bridge/resource/folder/QR support from share-native-slint with default toolkit features disabled. Its dependency graph contains no Slint renderer. Move shared support into an independent module before maintaining multiple production clients.

## Files and resources

Uploads/copies use unpublished staging followed by exclusive publication. Blocking jobs and ancestor reservations remain owned through cancellation. Containment, protected staging objects, symlink rejection and limits apply server-side.

Directory-backed public pages become isolated immutable snapshots. Unix avoids unrelated shared-tree scans; Linux/Android verify live mount origins. Embedded bundles require bounded validation but no ambient resource directory. Cached compression/validators belong to public resources, not user storage.

SelectedFilesStore maps exact names to retained parent capabilities, rejects duplicates and mutations, and does not list sibling files.

## HTTP and browser boundary

The browser retains its tools panel while switching local sidebar pages, preserving unsent drafts and QR input. Hidden tools pause text polling; leaving the authorized session unmounts the panel. Native preference writes suppress repeat attempts for the same failed snapshot and offer explicit retry.

Vite exports index.html and _next resources; no Node request server runs. The Rust service hosts the static manager and API. Native controls load only at recognized native/development origins; HTTP clients do not obtain host privileges from injected IPC.

Listings and operation/upload receipts are checked against requested destinations. Preview reads use download authorization. Focus restoration belongs to the initiating task and preserves intentional outside focus.

Files prefer7100; opt-in tools prefer7200. Actual ServiceLinks drive URLs. Tools share the file authority, expose no file routes, bound text to32KiB and clear it at Stop.

Egui's alpha.1 preferences default tools_enabled to true when absent and save explicit choices atomically with other settings. This client default does not change CLI/Tauri defaults or server authorization. The browser navigation uses advertised listener ports, preserves native browser navigation across origins and uses history state for same-origin page switches. Both pages retain the navigation rail.

## Platform adapters

Tauri desktop restricts host IPC to the main window and the isolated manager to its exact loopback origin. Tray state follows service transitions. Android fixes validated private resources before external selection, rechecks grants and owns foreground sharing/notification/tile lifecycle. iOS is foreground/private-storage only.

Slint/egui native desktop widgets serve embedded pages to receiving browsers without bundling a browser engine. Fonts, graphics and dialogs remain system dependencies. Both native Android adapters retain the host across Activity recreation, check external-path grants and own a foreground service with generation-checked Open/Stop notification actions. Slint uses NativeActivity/Skia and egui uses GameActivity/Glow. Shared-text and key editing use native Android input dialogs; direct egui IME composition is not yet accepted.

## Packaging and identity

Display branding comes from product.json. Stable application/resource/upgrade values come from config/native-identity.json. macOS trial bundles preserve Inout Next.app and the existing identifier; keep trials separate from installed Tauri editions. No renderer change silently changes installation/signing identity.

Native Windows resource compilation embeds config/windows-native.manifest as RT_MANIFEST/1 alongside shared icon/version resources. Its Common Controls v6 dependency activates system TaskDialogIndirect and runs as the invoking user. Egui packaging inspects the PE architecture, GUI subsystem and manifest dependency before creating a Windows archive.

All future releases require Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS device applications in the same release. An inspected universal macOS app can cover both desktop architectures. Alpha.1 includes an unsigned ARM64 IPA from the transitional foreground/private-storage Tauri host, with Sideloadly/AltStore self-signing instructions. There is no egui iOS adapter; physical installation and publisher signing remain unverified. Android alpha.1 explicitly migrates from Debug to FileInfra’s certificate while preserving its preview ID/version; incompatible installations require backup/uninstall. See [release policy](distribution/release-policy.md), [modules](modules.md), [API](../contracts/api-v1.md) and [platforms](platforms.md).

Native desktop status menus use event wakeups so Open/Stop works while the window is minimized. Closing to background is an explicit persisted preference; Quit remains available. Linux uses session D-Bus/StatusNotifier. The vendored muda0.20 macOS class-name patch isolates tray classes from Slint’s muda0.19 native menus; upstream licenses are retained.

Android directory/file dialogs call a private JNI host operation backed by the storage selection browser. The Activity never enumerates or validates user paths directly. Pages are bounded and exclude symlinks; actual Start revalidates through the storage provider. Quick Settings controls use the retained private host state and generation-checked Stop.

Native views retain only the latest private snapshot while backgrounded. State updates do not form an unbounded queue during long transfers; command completion and confirmation remain serialized by the host.

The egui presentation separates design tokens/widgets, views and closing preferences. Desktop uses a width-adaptive sidebar and toolbar; mobile retains bottom navigation. Share actions are pinned outside the content scroll area. Activity owns record presentation, tools is session-only and dialogs block the base interface. Closing choice remains local presentation state; exit and transfer interruption are serialized host commands.

Egui presentation animations follow actual host running state and local page changes. Desktop connection/actions use a width-adaptive column beside selection; mobile ownership and fixed actions remain unchanged. Reduce motion disables visual transitions; host commands never await animation completion.
