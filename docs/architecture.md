# Architecture

macOS egui packaging wraps the native executable in the stable Inout Next.app identity, with product display metadata, icon and licences. The unsigned trial remains separate from installed Tauri editions. Android native activity/storage/lifecycle adaptation is required to complete the four-platform minimum; desktop bridge reuse does not provide those adapters.

The egui/eframe comparison uses native Glow widgets and the existing share-host service. It temporarily references renderer-free bridge/resource/folder/QR modules from share-native-slint with toolkit features disabled. Host snapshots drive UI, commands remain bounded and live Apply uses revisions. User paths are handed to host/storage, never opened by the view. A shared support module is a later maintenance step.

## Native trial distribution

Slint trial packages embed only static browser assets, not a browser engine. The sharing desktop uses native widgets; receiving devices render the HTTP manager in their own browsers. Windows x86/x64 ZIPs require no WebView2. The separate legacy AppImage uses an Ubuntu 18.04-built executable, checks the highest GLIBC symbol against 2.27 and uses a checksum-pinned static Type 2 runtime with gzip SquashFS. Desktop fonts, graphics drivers and portal services remain system dependencies. egui/eframe comparison must reuse share-host and storage interfaces; it has not been implemented or adopted.

## Native workflow and optional tools

The 0.1.2 native host keeps Home and Settings separate. Storage resolves system directories and owns selected-file providers. SelectedFilesStore maps exact names to retained parent capabilities, rejects duplicates/symlinks and all mutation methods, and never lists sibling files. The host registers only files for this mode, plus explicitly enabled tools; HTTP cannot select ambient paths. Folder preferences remain durable, while file selections are session-only.

AccessControl retains 200 route/status/IP records without queries, headers or credentials. TransferControl retains existing bounded progress and receipts. Host-owned activity IPC exposes observations to the main window only; no guest history API exists. Starting a new listener resets history, while Stop retains the last access/transfer snapshot.

ToolsModule is opt-in. ToolsControl owns at most 32 KiB of session text, expected revision and update time; its mounted GET/PUT routes use the same authentication and mutation-origin checks as file APIs. Text never enters files or logs and is discarded at Stop. QR generation and SVG serialization run locally in React; generated geometry contains no unescaped input markup.

Desktop tray updates are published directly at Start/Stop and manager close, independently of renderer polling. Only the close-to-tray preference is persisted by storage; language/theme remain UI preferences and keys remain memory-only. Android notification ownership remains native; its tile restarts only retained, confirmed parameters after grant recheck, or opens setup after a cold launch.

[0.1.1](distribution/0.1.1.md) integrates the independent Rust service, static Vite + React browser manager, renderer-free host and transitional Tauri desktop/mobile compositions. Slint remains an optional desktop trial.

## Layers

| Layer | Responsibility |
| --- | --- |
| share-domain | Relative paths, products, permissions and module registry |
| share-storage | Capability filesystem provider, containment, safe publication, owned blocking I/O and resource isolation |
| share-http | Registered API routes, authorization/admission, streaming, transfer observations and immutable web resources |
| share-host | Renderer-free controller/session, policies, diagnostic ownership and labelled endpoints |
| CLI | Configuration and explicit server start/stop |
| Tauri | Native picker, isolated manager, platform lifecycle and Android bridge |
| Slint trial | Native rendering and bounded command bridge, independent permission drafts, preferences and diagnostics |
| Vite + React | Prerendered static manager, hydration, registered UI modules and accessible interaction |

HTTP modules and UI do not open user host paths. Providers implement the storage interface; availability and permissions remain separate. Disabled features mount no routes. Native IPC is restricted to the main host window, while the manager stays on its exact running loopback origin.

## Lifecycle and policy

Host transitions serialize selection/start/stop. Selected roots are validated and remembered without automatic restart. Tauri/CLI use bounded consecutive-port fallback; the structured Slint checked-start API reports a requested-port conflict. Active settings contain actual port and policy without returning keys. Runtime providers/router preparation and selection/save use blocking workers.

The controller supplies fixed listener/module availability and revision-checked independent permissions. Live updates affect new admissions; admitted bodies/provider work retain their original policy. Stop owns cancellation and diagnostics cleanup, drains requests within the configured deadline and releases the listener. Transfer observations remain bounded process-local state rather than durable resumable protocols.

## Files and public resources

Uploads and copies stage before exclusive collision-safe publication. Owned blocking operations and ancestor reservations survive cancellation until underlying work completes. Root containment, protected staging objects, symlink rejection and transfer limits apply server-side.

Directory-backed public pages are snapshotted only after isolation. Unix uses singly linked public files rather than scanning unrelated shared entries. Linux/Android additionally compare mount origins from live capability handles; ambiguous topology fails closed. Windows retains bounded identity enumeration. Embedded web bundles bypass ambient resource directories while retaining bounded validation.

HTTP caches bounded gzip/deflate variants and validators at bundle construction. Encoding negotiation, conditional requests, HEAD and range/content behavior use explicit contracts. Public pages remain outside the shared namespace. Static export and packaged-resource checks reject stale or altered generated files.

## Browser and native boundary

Vite builds React into index.html and _next, prerenders startup/metadata and hydrates the same tree. No production Node server runs. Native host code loads only at recognized native/development origins; ordinary HTTP managers do not gain native controls from injected IPC alone. Diagnostics chunks and invalid replies expose recovery without losing sharing controls.

Listings, operations and upload receipts must match requested destinations and required metadata. Feature registry and server capabilities determine visible actions, while HTTP authorization remains authoritative. Bounded previews use the existing authorized download API. Dialog/return-to-top/transfer recovery retain task-owned focus and preserve outside user focus.

Android separates resources, preferences and private shared files. It validates public resources against its private root before external selection and fixes them in an immutable WebBundle. External FUSE storage therefore supplies user files without becoming a public-resource lookup source; generic mount and hard-link checks remain intact. Explicit selection checks version-aware file grants; an owned foreground service survives Activity Home/recreation and exposes Stop. iOS keeps resources in the bundle and user files in private storage, stops on foreground loss and requires manual restart.

## Identity and validation

Product display values are generated from product.json; native installation/resource/upgrade identities are stable in config/native-identity.json. The Slint trial has independent internal packaging. No branding change silently changes native IDs or signing.

Real filesystem/HTTP tests, browser interaction/accessibility/layout checks, native/emulator tests and package-byte verification are distinct. Compilation does not establish device or installed-upgrade acceptance. See [requirements](requirements.md), [API](../contracts/api-v1.md), [modules](modules.md), [platforms](platforms.md) and [release guidance](distribution/0.1.1.md).

Files default to7100 and the opt-in tools listener to7200. A shared ServiceLinks
snapshot supplies actual bound ports to the UI; tools delegates authentication
to the file listener's PolicyControl, so login/logout/key revocation share the
same authority while tools exposes no file routes. Start prepares immutable
public assets once and Stop cancels both listeners and clears session text.
