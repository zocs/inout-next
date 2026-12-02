# Module interfaces

## Stable layers

- Domain: entry, relative path, permission, product and error models.
- Storage: asynchronous `FileStore` operations, owned blocking disk jobs and neutral streaming readers; no HTTP/native UI dependencies.
- HTTP modules: descriptors, dependencies and route registration against shared auth/policy/storage state.
- Web modules: provider, view, toolbar, inspector, selection-associated panel and ordinary panel contributions; shared context and typed API client.
- Hosts: CLI service configuration plus renderer-free `share-host` controller/session/diagnostics, consumed by Slint and transitional Tauri; no duplicated file operation implementation.

The target native app uses a Rust renderer; Vite builds the React HTTP manager. [Candidate evaluation](native-gui.md) follows Slint first with egui as the fallback. `share-host` extraction is complete; its controller/session have no toolkit dependency. Slint's opt-in workspace and bounded Tokio bridge are replaceable presentation adapters. Platform picker/grant adapters remain separate from session ownership; existing Tauri packages are transitional.

Windows renderer fallback and validated language/theme accessibility actions belong to that presentation adapter. They neither register HTTP modules nor replace the running controller/session. The native value-write path updates the existing catalog/theme binding; enabled state and current model values constrain the action.

Desktop and Android compositions consume the renderer-free `HostController`. The desktop composition selects a folder; `new_app_private` validates and preselects an owned mobile root and refuses root replacement. Native status exposes `storageKind`, `chooseFolder`, `openManager` and `foregroundOnly`. `HostSession` adds independent Stop/close requests, cancellation, confirmation, bounded cleanup and current-run receipts. Slint translates bounded commands and sanitized snapshots into native controls; monotonic completion acknowledgements survive coalesced progress. These contracts do not replace HTTP module manifests, authorization or storage move/copy capabilities. Older native clients/fixtures without the additive capability field retain desktop defaults.

The [Android preview.2 adapter](distribution/android-preview.md) materializes raw packaged web assets before Rust initialization, keeping them beside the private share rather than inside it. Foreground gating closes before asynchronous suspension cleanup; starts are checked around the awaited service start, pending stops drain before a restart, and resume only restores eligibility. Home/root Back retains a stopped host, while final destruction performs owned service cleanup. SAF, native foreground Service and local-manager/import UI remain separate host/provider work.

The six-field public `Product` remains a domain/API model. Stable native package/install values live in separate build configuration and do not enter feature state or HTTP models. Portable component validation also belongs to the domain boundary, including ASCII and superscript COM/LPT device names; modules continue to use the shared parser and typed errors.

## Initial features

| ID | Capability | Dependencies |
| --- | --- | --- |
| `files` | Directory browsing and content downloads | storage |
| `uploads` | Continuous streamed upload | files |
| `manage` | Directory creation, rename/move/file-copy/delete | files |

Disable uploads/manage by selecting only `files`. The API returns the available module IDs and effective permissions. The browser uses that manifest to render registered contributions. Server routes for disabled modules are not mounted, and permissions are still checked for mounted routes.

A new module supplies its manifest, routes and optional web contribution, then registers with the host. A replacement storage provider implements the storage trait. Neither requires modifying a file browser's internal state or introducing native paths into HTTP handlers.

Registration is compiled composition: add the descriptor/dependencies to the domain registry, route contribution to HTTP composition and optional entry to the web `featureRegistry`. Providers and contributions consume `ModuleRuntime` rather than another feature's private state. This is not runtime discovery of arbitrary binaries.

| Web contribution | Placement / ownership |
| --- | --- |
| `Provider` | Wraps descendants with module-owned state |
| `View` | Folder content area |
| `Toolbar` | Folder commands in registry order |
| `Inspector` | Inside the selected-entry inspector, after metadata and download |
| `SelectionPanel` | Immediately after the selected-entry inspector; supports management forms even without a selection |
| `Panel` | General folder panels, including transfer history |

`Inspector` and `SelectionPanel` are additive optional slots. `FeatureModule.module?` declares the server module required by a UI contribution; otherwise its own ID is used. The registered `preview` contribution uses `module: "files"` and additionally requires `capabilities.inline_preview`. It introduces no independent server route/module. The shell chooses contribution positions; a long transfer history cannot separate management actions from their selected entry. Navigation failure must not retain actionable rows belonging to a different folder.

Selection focus belongs to the shared shell lifecycle. `ModuleRuntime.select(entry, origin?, reveal?)` records the initiating control and optionally reveals the inspector. File selection and folder Details controls identify that origin; Details is available for independently permitted rename/delete as well as general management. Explicit inspector clearing returns focus there or to a stable current-folder control if it is unavailable. Passive refresh/reconciliation and management clearing do not restore selection focus. Modules use the shared contract rather than looking up another feature's DOM or private state.

Explicit management tasks use operation-owned focus independently of selection. Cancellation returns a connected feature-owned opener; successful operations use `ModuleRuntime.focusCurrentFolder()`, while failure keeps the relevant input/Cancel actionable. The small shared task-focus helper captures ownership before disabling/removal and abandons restoration if the user selects an unrelated focus destination while waiting. Management snapshots completion ownership before committing form removal and commits retained controls as enabled before its scheduled focus callback; stale task completions retain no focus authority. Upload history owns its Transfers heading destination; notice dismissal uses the shell callback. No passive update effect or private cross-module DOM query acquires focus.

Management also associates every pending task with its path, selection/creation identity and mounted form. Navigation closes old creation state; starting a new creation increments its identity. Layout-phase invalidation prevents delayed success/error/finalization from clearing a newer selection, draft, notice or busy state. Only the owning task can restore focus; an accepted operation may still refresh the listing.

The shell advances `ModuleRuntime.contentRevision` only after an accepted listing. Preview identity and `FileApi` content URLs include this revision, invalidating browser media/text caches after explicit refresh even if metadata is unchanged. Language/theme updates preserve it. Text preview requests one bounded 256 KiB range; images above 32 MiB wait for explicit loading. Failed decoding/requests retain recovery/download actions, and active or unsupported formats remain downloads.

The actual context includes permissions and `capabilities.file_move`, `directory_move` and `directory_copy`. Management renders rename/move/copy only when both policy and provider capability allow them; unsupported operations still fail on the server. Windows FsStore advertises no file/directory moves. Directory copy is currently unsupported on every provider.

Permissions additionally distinguish `rename` and `delete` from general `manage`. Creating directories, moving and copying use `manage`; rename/delete contributions can appear independently. Older HTTP responses without the additive flags retain their previous manage-based UI behavior. Public writes may be explicitly enabled; deletion still needs a key and authenticated server admission. Module availability and provider capability remain separate checks.

`PolicyControl` is an application-owned atomic admission authority, with revision-checked immutable permission/auth snapshots and no HTTP update route. It cannot enable absent modules. `TransferControl` retains stream/provider leases, bounded to 1,024 active and 200 terminal observations without an idle sampler. Admitted work survives policy changes; published/served receipts do not establish durable recovery or recipient saving. Native controls and browser ownership across authentication changes are pending integration, rather than implemented hot-unloading of modules.

`FileStore` uses neutral readers and typed metadata/errors for list/open/upload/mkdir/move/copy/remove. It reports move support and can return proven-isolated `WebAsset` snapshots; that asset method defaults to unsupported. Injection does not open `ServerConfig.root`. Providers must keep work owned by their futures so cancellation releases readers, unpublished stages and resources. FsStore closes a child inspection capability before parent-relative nonrecursive deletion, preserving Windows directory-handle semantics. Platform/provider limits are in [platforms](platforms.md).

FsStore's private blocking helper owns each listing or upload setup/write/prepare job and joins it on future drop. Capability handles, Stage and the 64 KiB upload buffer move with that job; exclusive publication stays on the async upload future. Listing checks cooperative cancellation between entries. Multithread cleanup hands off its worker, while current-thread drop may wait synchronously for kernel I/O. The helper changes no public provider/reader interface or module registration. Other filesystem metadata/mutations remain synchronous; [architecture](architecture.md) records those limits.

FsStore’s private `write_ancestors` registry reserves opened root/parent directory identities with refcounts during upload setup under mutation admission. The Stage retains its reservation across disk jobs and owned cancellation cleanup. Rename/move/removal of an active ancestor returns Conflict; reads and unrelated sibling moves continue. A short mutation lock covers publication and receipt metadata. This changes no public provider trait, HTTP route or feature registration and coordinates only that FsStore, excluding other instances/processes and external host changes.

FsStore retains valid unrelated `nsfs` namespace handles as opaque mount roots without disabling filesystem-resource isolation. An active, nested or covered opaque mount within the shared/public subtrees rejects the snapshot. Bind, layered-origin and bounded hard-link checks remain provider responsibilities.

`WebBundle` consumes validated bytes and caches MIME, original/optional gzip representations and their own strong ETags. Private compression and header-parsing modules enforce the shared 128 MiB retained payload budget and GET/HEAD revalidation without opening filesystem paths. Public resource delivery is a fallback, independent of the `files`/`uploads`/`manage` manifests and their authorization. `files()` and `bytes()` continue to report original files and bytes; raw plus retained gzip is the payload limit, not a whole-process memory cap. The [public-resource contract](../contracts/api-v1.md#public-resource-delivery) records negotiation and conditional responses.

An opened download exposes `FileReader`, which preserves optional seeking on its original handle. HTTP ranges call its positioning operation; an asynchronous stream-only provider can retain forward reading without implementing a filesystem path or reopening one. Upload readers keep their existing neutral streaming interface.

The shared HTTP `DownloadControl` validates 16–128 KiB buffers in 16 KiB steps, defaulting to 128 KiB. Hosts receive a clone from the running service. Each GET captures the setting once, so active transfers retain their starting buffer. This application-side control does not add a public HTTP tuning route or per-byte monitoring.

Uploads use a module-owned sequential XHR queue with progress, cancellation, error, finalizing and saved states. Transfer construction and active registration share each job’s error boundary, so a synchronous setup error marks that job failed, releases its active bookkeeping and allows the next queued file to proceed. Queued cancellation removes the job from pending scheduling immediately; terminal rows keep their File reference until Clear finished removes them and their phase entries. Unmount clears queue/phase ownership and late patches cannot recreate that state. Active transfer abort and disabled cancellation during finalization retain their behavior. Management owns its folder/operation forms and delete confirmation. Native host commands configure the enabled modules and consume the same HTTP lifecycle; they do not duplicate file operations or expose a JavaScript arbitrary-path setter.

This is composition through stable interfaces plus configurable availability. Native ABI plugin loading, hot-unloading active transfer modules and third-party executable plugins require a separate lifecycle/security design.

The [network recommendation module](network-selection.md) separates platform snapshots, deterministic endpoint ordering and QR rendering. The host exposes labelled IPv4 endpoints and Slint draws the selected LAN URL; Linux/Android classify platform facts while unknown metadata stays unknown. It consumes the actual listener port and manual selection without altering HTTP/file modules or running bindings. Change subscriptions, hotspot/recent-connection signals, successful-use feedback and cross-session choice remain planned.

## Native diagnostic extension

Diagnostics belong to the renderer-free `share-host` module, outside the public `files`/`uploads`/`manage` registry. The transitional Tauri host exposes its optional header activation and lazy panel through typed native IPC; the HTTP manager has a plain brand. Slint does not yet expose diagnostic controls. UI adapters consume the contract rather than shared host paths or another module's private state.

The Rust module owns temporary buffer validation, a private authentication handle and one bounded read-only loopback probe. It reuses the shared file API and the running service's `DownloadControl`. Cancellation and application-wide concurrency remain native lifecycle concerns; there is no public diagnostic HTTP route, saved test file or sampling when disabled. The panel owns each service session/action revision: old settings/probe replies, notices, errors and finalizers cannot alter a newer action. Stop/restart releases obsolete flags, while Cancel/Close retain their current ownership and focus behavior. Exact limits and data records are in [API v1](../contracts/api-v1.md).

## Brand and startup presentation

Vite replaces the browser build tool while retaining the React module registry, shared runtime, providers and slots. Build-time rendering and `hydrateRoot` share the same `App`; the exported initial startup is available before scripts execute. `out/index.html`, `_next/`, same-origin API use and development `localhost:3100` remain stable. This changes no HTTP manifest, storage capability or native command authority.

`Wordmark({name})` is a memoized presentation component used by the header, footer and startup. Its local 5×7 ASCII letter/digit glyphs support up to eight characters; unsupported or longer names fall back to wrapped text. It owns neither installation identity nor a diagnostic command. `Header` exposes an optional native-only activation callback with the initiating button, preserving keyboard and focus ownership independently of the rendered brand.

The page owns first readiness. `FileManager.onReady(product)` reports the first usable context, authentication or recovery screen; `NativeHost.onReady()` reports initial native status or error, including setup before a service runs. These optional callbacks are independent of file-feature state and `HostStatus.running`. Transitional-host passive timer/focus refreshes share one pending-request guard, separate from user-action admission; action revisions invalidate delayed status replies without blocking Start/Stop. `Startup({ready,name})` owns visual dismissal and computed CSS-duration/delay cleanup with a one-second ceiling; initial/live reduced motion completes it immediately at readiness. Later navigation and service changes do not reopen it, and controls do not depend on animation completion. Product substitution needs no change to storage, feature registries or lifecycle algorithms.

Slint compiles its product-aware matrix geometry and ordinary-text fallback through separate Rust/Slint presentation modules. It uses controller readiness, a bounded opacity exit and an explicit launch-time reduced-motion setting without delaying ready controls. This presentation remains independent of the session and native identity. Native OS motion detection and displayed-frame/assistive acceptance are pending; the browser component's CSS/DOM checks do not certify the native renderer.

## Localized HTTP presentation

The shared JSON client validates required status/context, listing-entry and mutation-result fields using neutral `response-shapes` predicates. Listing replies must echo the requested folder and use nonempty, slash-free entry names with corresponding child paths; mismatches retain folder recovery without actionable rows. Invalid successful replies use localized `unreadable_response` recovery; XHR upload requires a valid entry receipt before reporting Saved. Unknown additive fields and omitted optional rename/delete/inline-preview flags remain compatible. Explicit cancellation, 204 success, typed server errors and localized unavailable handling for finite out-of-Date-range timestamps retain their behavior. Shape checks grant no permission and do not replace server path validation or storage containment.

The HTTP manager uses typed local `en`, `zh-Hans` and `zh-Hant` catalogs, without an i18n runtime dependency. `resolveLocale(languages, preference)` walks the ordered system languages, parses language/script/region with `Intl.Locale`, resolves explicit Chinese Hans/Hant scripts before region hints, uses Traditional Chinese for scriptless TW/HK/MO tags and falls back to English. Extension and private-use tokens do not supply a script or region. Underscore separators are normalized; tags rejected by `Intl.Locale` are skipped so the next supported language can resolve. Explicit locale preferences take precedence over system languages. `useI18n()` exposes the effective locale, preference, catalog, preference setter and known-error rendering. Browser preferences use `share-ui.locale` and `share-ui.theme`, independent of product branding, and reject unsupported values or recover from denied storage.

`ModuleRuntime.notify` accepts ordinary strings, typed message descriptors and errors. Keep translated text at rendering boundaries; persisted notices/errors retain their message identity. API/selection/navigation/refresh/notification callbacks and module identities stay independent of dictionary state. Locale changes must not become connection-effect dependencies or provider keys. The separate theme provider applies a root `data-theme` attribute without subscribing file views to palette changes. Byte/date/number helpers use cached native Intl formatters for the bounded locale registry and default to English for existing callers.

Upload failures retain a contextual descriptor for a lost response: refresh the folder and check whether the file was saved before retrying. It rerenders in the current locale independently of ordinary connection errors; only a confirmed upload receipt marks a transfer Saved. Date formatting validates the constructed Date before invoking the cached formatter. Missing or unrepresentable timestamps use the localized Unavailable fallback without aborting file-row or selection rendering.

The existing Tauri WebView host also consumes this shared presentation layer as a transitional preview. Its diagnostic panel and dictionary remain lazy. Slint uses separate typed Rust catalogs with the same three languages, four accents and system/light/dark appearance; preference changes preserve drafts, the session and stable transfer-row models. A separate native preferences module atomically saves validated presentation/sharing drafts without keys. Native live-setting/diagnostic controls are pending. HTTP presentation contracts do not choose the final toolkit; Slint adoption remains subject to platform, assistive, distribution and measured-performance gates.

## Planned Store Compositions

[Store readiness](distribution/store-readiness.md) keeps mobile permissions/lifecycle, signing/build numbers, privacy disclosures and optional store integrations in native/distribution compositions. SAF and Apple security-scoped grants are storage/provider concerns; unsupported publication/move operations remain unavailable rather than bypassing containment/collision requirements. Android Service ownership and iOS finite/foreground sharing use the shared service contract with distinct platform lifetimes.

The default cross-channel composition should remain buildable as free software without proprietary Play/advertising/tracking SDKs. A future channel integration must declare its dependencies, data behavior and an independent free-software build where F-Droid is targeted. Store builds use compiled modules and packaged static assets; downloading executable feature plugins or remotely changing native features is excluded. New data flows, permissions and SDKs update the [privacy inventory](distribution/privacy-data-inventory.md) and channel gates before release.
