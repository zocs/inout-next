# Module interfaces

Preview.6 source fixes Unix large-folder startup, moves initialization off the runtime thread, remembers native folder choices and defaults desktop sharing to LAN/QR. Android adds user-initiated external folder authorization and native selection; build100008. Ubuntu18.04/glibc2.27 service compatibility is verified separately from Tauri/WebKitGTK desktop support. See [preview.6](distribution/preview-0.1.1-6.md) for per-platform packages, signing and runtime limits.


Current build checkpoint: [0.1.1-preview.5](distribution/preview-0.1.1-5.md) adds the frosted connection UI and locally built Intel macOS/iOS ARM64 plus Linux/Android ARM64 artifacts. Android and iOS artifacts are unsigned; compilation, package inspection and actual device/installation validation remain separate. See the release guide for exact scopes.

The [0.1.1 preview](distribution/preview-0.1.1.md) keeps these contracts across
desktop and iOS private-storage hosts. Runner/test changes do not enable
disabled modules or replace server-side permission checks.

## Stable layers

- Domain: entry, relative path, permission, product and error models.
- Storage: asynchronous `FileStore` operations and neutral streaming readers; no HTTP/native UI dependencies.
- HTTP modules: descriptors, dependencies and route registration against shared auth/policy/storage state.
- Web modules: provider, view, toolbar, selection-associated panel and ordinary panel contributions; shared context and typed API client.
- Hosts: CLI/Tauri/native service configuration and shutdown; no duplicated file operation implementation.

The target native app uses a Rust renderer; Next.js remains the HTTP manager. [Candidate evaluation](native-gui.md) precedes adoption. Renderer-independent controller extraction, platform picker/grant adapters and service ownership remain separate from toolkit widgets; the current Tauri composition is a transitional host.

Desktop, Android and iOS host compositions share `HostController`. The desktop composition selects a folder; `new_app_private` validates and preselects an owned mobile root and refuses root replacement. Native status exposes `storageKind`, `chooseFolder`, `openManager` and `foregroundOnly`. These host capabilities control local setup and do not replace HTTP module manifests, permissions or storage move/copy capabilities. Older native clients/fixtures without the additive field retain desktop defaults.

The Android adapter materializes packaged assets separately from shared files.
Current [background source](distribution/android-background.md) adds
`backgroundSharing` capabilities only with its native foreground-service
composition. Service ownership is checked around starts; Home retains active
sharing across Activity recreation, while Stop/task removal/service timeout
drain it. Resume does not revive a
stopped session. Published preview.2 retains its earlier foreground-only policy.
SAF and local-manager/import UI remain separate provider/host work.
The 0.1.1-preview.4 direct release preserves these module/storage contracts and
uses an independent canonical package with a verified FileInfra certificate.
Theme painting and emulator measurements remain host/presentation concerns;
they add no HTTP routes or storage-provider bypass.

The iOS private-storage adapter serves assets/web from the application bundle and uses an independent Application Support/shared root. Its native picker/local-manager capabilities are unavailable and enforced in Rust. Foreground start gating, suspension drain and manual restart reuse the Android/desktop controller contract. The simulator build/test composition remains separate from document grants, a signed device archive and toolkit adoption.

The six-field public `Product` remains a domain/API model. Stable native package/install values live in separate build configuration and do not enter feature state or HTTP models. Portable component validation also belongs to the domain boundary, including ASCII and superscript COM/LPT device names; modules continue to use the shared parser and typed errors.

## Initial features

| ID | Capability | Dependencies |
| --- | --- | --- |
| `files` | Directory browsing and content downloads | storage |
| `uploads` | Continuous streamed upload | files |
| `manage` | Directory creation, rename/move/file-copy/delete | files |

Disable uploads/manage by selecting only `files`. The API returns the available module IDs and effective permissions. The browser uses that manifest to render registered contributions. Server routes for disabled modules are not mounted, and permissions are still checked for mounted routes.

Shared request-lifecycle handling advertises HTTP/1.x connection closure after
errors with potentially unread bodies, including upload collisions and rejected
admission. Clients use a new connection for subsequent operations.

A new module supplies its manifest, routes and optional web contribution, then registers with the host. A replacement storage provider implements the storage trait. Neither requires modifying a file browser's internal state or introducing native paths into HTTP handlers.

Registration is compiled composition: add the descriptor/dependencies to the domain registry, route contribution to HTTP composition and optional entry to the web `featureRegistry`. Providers and contributions consume `ModuleRuntime` rather than another feature's private state. This is not runtime discovery of arbitrary binaries.

| Web contribution | Placement / ownership |
| --- | --- |
| `Provider` | Wraps descendants with module-owned state |
| `View` | Folder content area |
| `Toolbar` | Folder commands in registry order |
| `SelectionPanel` | Immediately after the selected-entry inspector; supports management forms even without a selection |
| `Panel` | General folder panels, including transfer history |

`SelectionPanel` is an additive optional slot. The shell chooses contribution positions, not module IDs; a long transfer history cannot separate management actions from their selected entry. Navigation failure must not retain actionable rows belonging to a different folder.

Selection focus belongs to the shared shell lifecycle. File selection and folder Details controls identify the initiating control; explicit inspector clearing returns focus there or to a stable current-folder control if it is unavailable. Passive refresh/reconciliation and management clearing do not restore selection focus. Modules use the shared selection contract rather than looking up another feature's DOM or private state.

Explicit management tasks use operation-owned focus independently of selection. Cancellation returns a connected feature-owned opener; successful operations use `ModuleRuntime.focusCurrentFolder()`, while failure keeps the relevant input/Cancel actionable. The small shared task-focus helper captures ownership before disabling/removal and abandons restoration if the user selects an unrelated focus destination while waiting. Upload history owns its Transfers heading destination; notice dismissal uses the shell callback. No passive update effect or private cross-module DOM query acquires focus.

The actual context includes permissions and `capabilities.file_move`, `directory_move` and `directory_copy`. Management renders rename/move/copy only when both policy and provider capability allow them; unsupported operations still fail on the server. Windows FsStore advertises no file/directory moves. Directory copy is currently unsupported on every provider.

Permissions additionally distinguish `rename` and `delete` from general `manage`. Creating directories, moving and copying use `manage`; rename/delete contributions can appear independently. Older HTTP responses without the additive flags retain their previous manage-based UI behavior. Public writes may be explicitly enabled; deletion still needs a key and authenticated server admission. Module availability and provider capability remain separate checks.

`PolicyControl` is an application-owned atomic admission authority, with revision-checked immutable permission/auth snapshots and no HTTP update route. It cannot enable absent modules. `TransferControl` retains stream/provider leases, bounded to 1,024 active and 200 terminal observations without an idle sampler. Admitted work survives policy changes; published/served receipts do not establish durable recovery or recipient saving. Native controls and browser ownership across authentication changes are pending integration, rather than implemented hot-unloading of modules.

`FileStore` uses neutral readers and typed metadata/errors for list/open/upload/mkdir/move/copy/remove. It reports move support and can return proven-isolated `WebAsset` snapshots; that asset method defaults to unsupported. Injection does not open `ServerConfig.root`. Providers must keep work owned by their futures so cancellation releases readers, unpublished stages and resources. FsStore closes a child inspection capability before parent-relative nonrecursive deletion, preserving Windows directory-handle semantics. Platform/provider limits are in [platforms](platforms.md).

An opened download exposes `FileReader`, which preserves optional seeking on its original handle. HTTP ranges call its positioning operation; an asynchronous stream-only provider can retain forward reading without implementing a filesystem path or reopening one. Upload readers keep their existing neutral streaming interface.

The shared HTTP `DownloadControl` validates 16–128 KiB buffers in 16 KiB steps, defaulting to 128 KiB. Hosts receive a clone from the running service. Each GET captures the setting once, so active transfers retain their starting buffer. This application-side control does not add a public HTTP tuning route or per-byte monitoring.

Uploads use a module-owned sequential XHR queue with progress, cancellation, error, finalizing and saved states. Management owns its folder/operation forms and delete confirmation. Native host commands configure the enabled modules and consume the same HTTP lifecycle; they do not duplicate file operations or expose a JavaScript arbitrary-path setter.

This is composition through stable interfaces plus configurable availability. Native ABI plugin loading, hot-unloading active transfer modules and third-party executable plugins require a separate lifecycle/security design.

The planned [network recommendation module](network-selection.md) separates platform snapshots/events, a deterministic address selector and QR rendering. It consumes the actual listener port and explicit user choice; it does not alter HTTP/file modules or running interface bindings. Missing platform metadata must produce conservative labels and recommendations. Current private-storage mobile controls implement address open/copy and
explicit primary-address selection and an enlarged LAN QR; encoding is independently decoded in browser tests.
Desktop shares this presentation with start-time IPv4 LAN addresses. The automatic selector, interface
classification and network-event subscriptions remain pending.

## Native diagnostic extension

Diagnostics belong to the native host, outside the public `files`/`uploads`/`manage` registry. The optional header activation callback exists only in the native host; the HTTP manager has a plain brand. Its panel is lazy-loaded and consumes a typed IPC contract rather than shared host paths or another module's private state.

The Rust module owns temporary buffer validation, a private authentication handle and one bounded read-only loopback probe. It reuses the shared file API and the running service's `DownloadControl`. Cancellation and application-wide concurrency remain native lifecycle concerns; there is no public diagnostic HTTP route, saved test file or sampling when disabled. The panel owns each service session/action revision: old settings/probe replies, notices, errors and finalizers cannot alter a newer action. Stop/restart releases obsolete flags, while Cancel/Close retain their current ownership and focus behavior. Exact limits and data records are in [API v1](../contracts/api-v1.md).

## Brand and startup presentation

`SharingHelp` is host-only presentation using native details/summary. It collects
storage, port, key and lifecycle instructions without hiding controls or altering
service configuration. The material stylesheet adds no module, permission or
runtime dependency; disabled file modules still supply no actions or routes.

`SharingAddresses` is a host presentation component, independent of HTTP feature
registration. A larger static QR and primary address precede a collapsed list.
Manual selection keeps the current valid address in the active UI session; a missing
choice falls back to the first valid candidate. An accessible native HTML dialog
provides enlargement. No platform metadata is inferred from IPs, and switching
does not bind a different interface or restart sharing. Network events/recommendation
remain an independent module milestone. Startup includes a bounded decorative pixel
signal, disabled for reduced motion and cancelled when ready.

`Wordmark({name})` is a memoized presentation component used by the header, footer and startup. Its local 5×7 ASCII letter/digit glyphs support up to eight characters; unsupported or longer names fall back to wrapped text. It owns neither installation identity nor a diagnostic command. `Header` exposes an optional native-only activation callback with the initiating button, preserving keyboard and focus ownership independently of the rendered brand.

The page owns first readiness. `FileManager.onReady(product)` reports the first usable context, authentication or recovery screen; `NativeHost.onReady()` reports initial native status or error, including setup before a service runs. These optional callbacks are independent of file-feature state and `HostStatus.running`. `Startup({ready,name})` owns visual dismissal and computed CSS-duration/delay cleanup with a one-second ceiling; initial/live reduced motion completes it immediately at readiness. Later navigation and service changes do not reopen it, and controls do not depend on animation completion. Product substitution needs no change to storage, feature registries or lifecycle algorithms.

## Localized HTTP presentation

The HTTP manager uses typed local `en`, `zh-Hans` and `zh-Hant` catalogs, without an i18n runtime dependency. `resolveLocale(languages, preference)` walks the ordered system languages, parses language/script/region with `Intl.Locale`, resolves explicit Chinese Hans/Hant scripts before region hints, uses Traditional Chinese for scriptless TW/HK/MO tags and falls back to English. Extension and private-use tokens do not supply a script or region. Underscore separators are normalized; tags rejected by `Intl.Locale` are skipped so the next supported language can resolve. Explicit locale preferences take precedence over system languages. `useI18n()` exposes the effective locale, preference, catalog, preference setter and known-error rendering. Browser preferences use `share-ui.locale` and `share-ui.theme`, independent of product branding, and reject unsupported values or recover from denied storage.

`ModuleRuntime.notify` accepts ordinary strings, typed message descriptors and errors. Keep translated text at rendering boundaries; persisted notices/errors retain their message identity. API/selection/navigation/refresh/notification callbacks and module identities stay independent of dictionary state. Locale changes must not become connection-effect dependencies or provider keys. The default Slate/Indigo palette keeps the existing evergreen preference identifier so stored choices survive the display-label change. The separate theme provider applies a root `data-theme` attribute without subscribing file views to palette changes. Byte/date/number helpers use cached native Intl formatters for the bounded locale registry and default to English for existing callers.

Upload failures retain a contextual descriptor for a lost response: refresh the folder and check whether the file was saved before retrying. It rerenders in the current locale independently of ordinary connection errors; only a confirmed upload receipt marks a transfer Saved. Date formatting validates the constructed Date before invoking the cached formatter. Missing or unrepresentable timestamps use the localized Unavailable fallback without aborting file-row or selection rendering.

The existing Tauri WebView host also consumes this shared presentation layer as a transitional preview. Its diagnostic panel and dictionary remain lazy. The intended final native application uses a Rust GUI; toolkit selection is pending measured Slint/Iced/egui assessment. These HTTP contracts do not choose the final native toolkit.

## Planned Store Compositions

[Store readiness](distribution/store-readiness.md) keeps mobile permissions/lifecycle, signing/build numbers, privacy disclosures and optional store integrations in native/distribution compositions. SAF and Apple security-scoped grants are storage/provider concerns; unsupported publication/move operations remain unavailable rather than bypassing containment/collision requirements. Android Service ownership and iOS finite/foreground sharing use the shared service contract with distinct platform lifetimes.

The default cross-channel composition should remain buildable as free software without proprietary Play/advertising/tracking SDKs. A future channel integration must declare its dependencies, data behavior and an independent free-software build where F-Droid is targeted. Store builds use compiled modules and packaged static assets; downloading executable feature plugins or remotely changing native features is excluded. New data flows, permissions and SDKs update the [privacy inventory](distribution/privacy-data-inventory.md) and channel gates before release.
