# Architecture

Unix public-asset validation uses the opened assets’ hard-link counts and ancestor
identities, rejecting multiply linked assets and overlapping roots without a full
shared-tree traversal. Linux additionally compares filesystem paths from bounded mount topology to reject bind aliases. Windows retains bounded shared-identity enumeration.
Async startup offloads provider construction and immutable asset/router preparation
to blocking workers, then binds the listener. Native folder preferences belong to
the storage layer; no UI/HTTP module opens host paths. The Android bridge checks
OS file access and provides native selected paths, while Rust applies containment
and publication rules.

Preview.6 source fixes Unix large-folder startup, moves initialization off the runtime thread, remembers native folder choices and defaults desktop sharing to LAN/QR. Android adds user-initiated external folder authorization and native selection; build100008. Ubuntu18.04/glibc2.27 service compatibility is verified separately from Tauri/WebKitGTK desktop support. See [preview.6](distribution/preview-0.1.1-6.md) for per-platform packages, signing and runtime limits.


Previous build checkpoint: [0.1.1-preview.5](distribution/preview-0.1.1-5.md) adds the frosted connection UI and locally built Intel macOS/iOS ARM64 plus Linux/Android ARM64 artifacts. Android and iOS artifacts are unsigned; compilation, package inspection and actual device/installation validation remain separate. See the release guide for exact scopes.

The runtime is an independently implemented Rust file service. Next.js exports static browser assets; current Tauri hosts own window/service lifecycle. The target application uses a Rust-rendered GUI with a renderer-independent controller, keeping Next.js for HTTP browsers. Node builds the web UI and Python supports configuration/packaging/verification; neither is a delivered file-server runtime or request handler.

```mermaid
flowchart TB
  web["Next.js static UI + module slots"] -->|same-origin /api/v1| http["Rust HTTP modules + auth/policy"]
  cli["CLI host"] --> lifecycle["Shared service lifecycle"]
  desktop["Tauri host"] --> lifecycle
  android["Android host / Rust JNI"] --> lifecycle
  ios["iOS foreground host / static Rust library"] --> lifecycle
  foregroundService["Android dataSync foreground Service"] --> lifecycle
  lifecycle --> http
  http --> storage["FileStore interface"]
  storage --> fs["Capability filesystem provider"]
  storage -.-> saf["Future Android document provider"]
  domain["Domain models / relative paths / errors"] --> http
  domain --> storage
  product["product.json"] --> web
  product --> lifecycle
  product --> desktop
  product --> android
  product --> ios
  identity["Stable native installation metadata"] --> desktop
  identity --> android
  identity --> ios
```

## Modules

The [0.1.1-preview.4 release](distribution/preview-0.1.1-4.md) keeps these storage,
authorization and module interfaces. Android's native Service owns background
sharing; its direct signing channel does not change HTTP authority or storage.

`share-domain` contains portable path validation, entry/error/permission/product models. Windows reserved device stems, including superscript COM/LPT names, are rejected in each relative component without banning ordinary Unicode. `share-storage` exposes a trait and a real filesystem implementation with capability-relative I/O and staged publication. `share-http` registers feature routes, authentication, policy and lifecycle without bypassing storage. `share-cli` configures and runs the shared service. The desktop application is a separate build composition consuming the same Rust library.

The feature registry contains `files` (listing/download), `uploads` (streamed creation) and `manage` (directory/mutation operations). Uploads/manage require files. Configuration dependency errors are explicit. Disabled modules have no mounted routes; reported permissions are the intersection of module availability and server policy.

Web modules register view/toolbar/panel contributions. Shared application context supplies the current path, selected entry, permissions, refresh callback and API client. A file browser renders contributions through slots so an upload module can be removed without editing its private view.

The current web registry also supports module providers, allowing uploads and management to own their panel state. An optional `SelectionPanel` contribution sits immediately after the inspector; ordinary panels follow, so transfer history does not separate actions from the selected entry. Toolbar order stays independent of that placement. All file operations use the typed `FileApi`; XHR transfers retain `File` references and stream browser bodies without constructing whole-file JavaScript buffers. The upload queue is sequential and distinguishes sent bytes, finalization and confirmed publication. Requested-folder state must not expose actionable rows from a previous successful listing after navigation fails.

The shell owns selection focus through the shared callback contract. Explicit inspector clearing restores the file/folder selection origin, with a stable current-folder fallback when it is disconnected. Passive refresh and management selection clearing do not perform that selection handoff. Explicit task cancellation/completion separately captures operation-owned focus before controls disable or disappear, preserves any unrelated focus deliberately chosen while waiting, and uses surviving openers, retained failure controls or the generic `ModuleRuntime.focusCurrentFolder()` destination. History clearing uses its own surviving heading. Module composition does not require feature-specific DOM queries or overload selection origins.

## Contracts and lifecycle

The [native GUI evaluation](native-gui.md) keeps egui as the first feasibility candidate, Slint as the documented mobile/declarative alternative and Iced as a desktop fallback. Toolkit adoption is undecided. The intended UI event loop dispatches bounded messages to an application-owned Rust runtime; Tokio handles networking/asynchronous storage without blocking widget callbacks. Pickers, storage grants, native lifecycle, branding and signing remain separate adapters. The current `HostController` still resides in the Tauri composition; extracting it before the final GUI/live-settings work is pending.

The API uses `/api/v1` and stable JSON models documented in `contracts/api-v1.md`. Static assets and API share an origin. Browser downloads use HttpOnly session cookies; data uploads use streams rather than whole-file conversion.

The request-lifecycle middleware explicitly closes HTTP/1.x connections when
an error can leave a request body unread. This lets clients establish a fresh
connection after an early rejection without draining arbitrary untrusted data.
HTTP/2 responses omit connection-specific headers.

CLI/native startup defaults to 5050. The application-side start_with_port_fallback retries only real address-in-use bind failures across at most 20 consecutive ports, without wrapping past 65535; port zero keeps OS assignment. It validates policy/resources once and preserves bind address and module availability. Strict start/start_with_store still bind exactly the requested address. Native status displays and retains the successful port for its next start.

A host builds a service configuration, binds a listener and gets a handle containing the actual address and controlled shutdown. Android's current adapter requires acknowledged foreground-service ownership before starting and retains its runtime across Activity recreation. Notification Stop and platform timeout cancel the listener. iOS remains foreground-only. Static UI deployment paths are separate from shared data paths.

`ServerConfig::new`, `start` and `RunningServer::{address,request_stop,stop}` form the shared lifecycle. `start_with_store`/`router_with_store` support a replaceable provider without opening `config.root`. Whole-request cancellation and tracked drain cover body extraction and storage futures; explicit stop reports a missed two-second drain deadline.

`PolicyControl` publishes immutable permission/authentication snapshots atomically. `PolicyUpdate` supplies the expected revision, six action flags and `KeyUpdate::{Keep,Replace,Remove}`. Stale/invalid changes preserve the whole current snapshot; mounted-module availability cannot be expanded by a permission edit. Explicit public upload/general-management/rename is permitted, while deletion requires a configured key and authenticated admission. Permission-only edits retain the same session store; key replacement supplies a new one. Every admitted handler and GET body retains its snapshot independently of later changes. The control is Rust application authority, with no public HTTP settings endpoint.

`RunningServer::transfer_control()` exposes bounded process-local observations. Leases cover pending provider work, uploads/copies and GET response bodies; HEAD creates no transfer. Chunk-level counts and terminal publication/served/interrupted/failed states need no sampler. At most 1,024 active and 200 terminal records are retained. Known-size copy receipts report the published logical size; unknown-size copies remain unmeasured. Served means downstream body bytes rather than recipient-side saving. Native history and permission IPC/UI integration remain pending, including browser provider ownership across permission/authentication changes.

Downloads use a 128 KiB default read buffer. `DownloadControl` holds one validated shared setting, accepting 16–128 KiB in 16 KiB increments; handlers snapshot it once at request entry, so an adjustment affects subsequent requests. Buffer tuning adds no sampler or HTTP configuration endpoint; transfer observations separately count yielded chunks. Hosts obtain the application-side handle from `RunningServer::download_control()`.

`OpenFile` retains a `FileReader` backed by either the original seek-capable handle or an asynchronous read-only stream. Range positioning uses that object instead of reopening a pathname. The filesystem path seeks directly to the requested offset and checks a missing prefix; stream-only providers keep a bounded forward-read fallback. Metadata and content therefore retain the same opened-file identity while high-offset filesystem ranges avoid discarding every preceding byte.

The filesystem provider uses no-follow directory capabilities, exclusive native rename on Linux/Android/Apple-family targets and exclusive hard-link publication of internal stages on Windows. Windows user moves are unsupported. Empty reserved `INOUTTMP` containers persist across operations; guards remove unpublished files and register active object identities to reject aliases. Nonrecursive user-folder deletion accounts for an empty internal container and closes its inspected child capability before removing the folder through its parent. Windows directory capabilities deliberately deny delete sharing; this lifetime correction preserves the existing containment and nonempty-directory checks.

Static assets come through `FileStore::web_assets`, whose default is unsupported. `FsStore` proves separation against its actual root, rejects overlap/symlink/hard-link aliases, and returns bounded byte snapshots. HTTP serves the snapshot map instead of an ambient live directory. Limits are 128 MiB/10,000 asset files/depth128. Unix uses hard-link/ancestor checks; Linux additionally bounds mount-table validation to4MiB/16,384 entries. Windows retains the100,000-entry shared scan. Startup preparation runs on blocking workers and fails closed when isolation cannot be proved.

Tauri exposes local-main-window commands for status, native folder selection, start, stop, manager open, key generation and six diagnostic controls. Desktop's separate `files` webview loads the loopback service without native capabilities and cannot navigate off that exact origin or create popup windows. Android advertises and enforces unavailable folder/manager commands. The Next entry chooses host controls only at internal Tauri/development origins; injected Tauri IPC alone never switches an HTTP file-manager page to native controls. Desktop manager close stops sharing; app quit owns shutdown independently of a pending folder picker.

Native status includes nullable sanitized `activeSettings`: actual network binding, listener port, upload/management permissions and whether authentication is configured. `capabilities` separately describes folder versus app-private storage, folder/manager availability and foreground-only lifetime. The host sets effective settings only after successful start and clears them before stop. Running UI controls use that status after reload; stopped controls use local setup drafts. Status and browser storage never recover the access key. The exact additive contract is in [API v1](../contracts/api-v1.md).

Android composes `files/shared` as the fixed private share, beside `files/runtime-assets/web`. `MainActivity` materializes original APK web bytes before Rust starts, reading a bounded, sorted SHA-256 index through `InputStream`. It verifies every source/destination, stages a complete replacement and repairs tampered caches without touching shared files. The index is outside the public web tree. Runtime assets retain the existing128 MiB/10,000-file/depth128 bounds and filesystem snapshot/containment contract; release startup has no repository fallback.

Android pause closes the foreground start gate synchronously. With acknowledged native Service ownership, suspension and Activity destruction retain the listener and runtime; global host state is reused on recreation. Without ownership, suspension schedules bounded cleanup, and transition serialization prevents an in-flight start from reopening a stopped session. Root Back backgrounds the single host task like Home. Resume restores eligibility and never starts a stopped session. Notification Stop, task removal and platform timeout cancel sharing. Desktop retains framework exit after cleanup. SAF and a second manager Activity remain unavailable.

Native diagnostics are disabled by default and lazily loaded after five app-name activations within five seconds. A Rust-owned module validates temporary settings and one read-only loopback HEAD/range probe, retaining any configured access key privately. A single application-wide permit prevents overlapping tests across service restarts. The probe owns its Hyper connection/request futures, reads at most 64 MiB with at most eight connections, and cancels on explicit Cancel, mode disable, Stop, exit or caller drop; its deadline is 30 seconds. Host lifecycle locks are released before network work. The panel guards initialization, settings/probe replies, errors and finalizers with session/action ownership. Stop/restart releases old flags; an obsolete completion cannot restore a sample or clear a newer action's busy state. Closing the panel restores defaults and returns focus to its opener. There is no telemetry or diagnostic file output; inactive diagnostics do no sampling.

The page owns a single initial-readiness state, separate from sharing being active. `FileManager` reports its first usable context, authentication screen or connection error; `NativeHost` reports its first status or recoverable IPC error, including stopped/no-folder setup. Their optional callbacks do not alter feature state or restart startup during navigation, retry or Start/Stop. Startup owns only its presentation, an Escape listener while waiting and bounded exit cleanup. Removal uses computed screen/wordmark CSS transition durations and delays, capped at one second, with immediate initial/live reduced-motion cleanup. Ready controls and error recovery are usable independently of visual completion. No animation loop participates in service startup or file transfers.

iOS composes an immutable bundle assets/web tree and a separate Application Support/shared root through the same private-host interface. Window suspension closes the start gate and drains the owned service; resume only restores eligibility. The simulator-only XcodeGen composition explicitly links the Rust static archive and rejects non-system absolute library dependencies before installation/testing. It adds no filesystem HTTP bypass, document grant, background mode or dynamic feature loader.

Desktop packaged assets map to `resource_dir/web`; Android uses its validated private materialization. Release builds never search the working directory or repository; the desktop repository fallback exists only in debug. Next exports the same static app consumed by the service and native host; CI reuses the Linux-tested export between ordered Android and desktop targets.

## Branding and identity

Presentation material overrides live in `apps/web/src/app/material.css`, loaded after the
shared base styles. Semiopaque surfaces and static background washes supply depth;
backdrop blur is limited to the header and modal dialogs, with opaque contrast/
transparency fallbacks. There is no new animation, network or rendering dependency.
The host's `SharingHelp` uses native details/summary for optional guidance.
Foreground restrictions/errors remain visible; Start/Stop is the first form row.
This changes presentation only and retains storage, permissions, native status,
session ownership, feature availability and product/installation boundaries.

Native host status polling is a presentation concern. Queries are serialized
and skipped for hidden pages; visibility/focus return requests fresh status.
Equal status snapshots retain React state and skip commits. Revision checks
prevent older polls from replacing a newer Start/Stop outcome, while user
actions remain available during a slow status query. Connection and QR
components memoize unchanged inputs. Polling does not own the Rust listener
or Android foreground Service.

Explicit theme changes update the palette before paint and temporarily disable
button interpolation for two animation frames. Pending callbacks are cancelled
on newer changes; normal hover/press transitions resume afterward. This is
presentation state, with no permission or service-lifecycle change. Emulator
performance tooling stays outside the delivered runtime.

Branding is read from the six-field `product.json`. Native installation metadata is read separately from `config/native-identity.json`, with a matching application ID, stable `product_name` and explicit `wix_upgrade_code`. Synchronization validates both before writing generated frontend/desktop/distribution metadata. Tauri `productName` comes from stable installation metadata; the main-window title comes from mutable display branding. This preserves Debian package/resource and NSIS installation/registry identity across a display rename and pins the optional MSI upgrade UUID. OS installation labels remain stable until an explicit migration. Package names such as `share-domain` and the HTTP Product contract remain unchanged.

The display name is **inout**, with `inout-next` retained as the repository/distribution slug. A memoized product-aware wordmark supplies the header, footer and startup with local SVG glyphs and a legible text fallback. The native header's optional activation callback remains separate from this presentation; a wordmark in the HTTP manager grants no native command capability.

The packaging identity probe copies an existing native executable into temporary target folders, generates baseline/renamed fixture configurations and runs Tauri `bundle`. It compares actual Debian control/resource fields or emitted NSIS template identity while leaving primary outputs and the web export intact. Config/title and emitted-package checks do not establish native runtime rebranding or an installed upgrade.

## Store and platform adapters

The [dated distribution requirements](distribution/store-readiness.md) constrain platform/build compositions rather than the domain/API. Store identity, explicit platform build numbers, signing roles, permissions, privacy material and compiled feature selection remain separate from mutable display branding. No proprietary store SDK is a core dependency, and store baselines bundle the static Next export rather than downloading code that changes native features.

Current Android source uses a non-exported `dataSync` foreground Service to own
process priority and user-visible Stop. Rust retains the listener and storage
interface. Starts are serialized with notification establishment; failure and
service destruction stop the listener. Suspension retains sharing only while
service ownership is active. iOS keeps its foreground-only suspension policy.
The published older Android preview stops on suspension. SAF/document grants
remain provider work; SDK-aware network and physical power-policy checks remain
separate. [Background sharing](distribution/android-background.md) records scope.

iOS requires foreground/allowed finite task lifetime and security-scoped document grants; it cannot assume an unlimited background service. A Mac App Store composition separately adds sandboxed selected-folder/bookmark access, appropriate network entitlements, signed resources and `.app`/`.pkg` packaging. Android foreground tests do not establish either Apple mobile lifetime or persistent sandbox grants.

The F-Droid recipe must build web/Rust/Android outputs from one public source/lock set in a clean environment and record accepted build-tool origins. Reproducibility and signing-channel continuity require actual APK evidence. The [privacy data inventory](distribution/privacy-data-inventory.md) records the current application's data paths; future native permissions, SDKs, transport/pairing and logging update it before release. These adapters/packaging/privacy implementations remain future work.

## Current status

The [0.1.1 preview](distribution/preview-0.1.1.md) has six passing main CI
platform stages and a separately passing iOS simulator run. The isolated Apple
workflow verifies production-source equality before reusing the accepted static
export, keeping test/runner adaptations separate from package contents.

The Rust, CLI, web, desktop, Android dataSync and iOS private-storage foreground compositions are implemented. [Apple source validation](distribution/apple-preview.md) records the Intel macOS relocated-window/quit check and iOS 26.5 x86_64 native-control tests separately from signing, physical-device and renderer adoption. [Desktop preview.1](distribution/preview.md) and [Android foreground preview.2](distribution/android-preview.md) have separate package provenance and usage scopes. Android release-APK runtime checks use an API36 x86_64/4 KiB emulator and actual HTTP/browser/accessibility operations; physical arm64/16 KiB/Wi-Fi remain separate. Windows native picker, manager, supported writable operations and shutdown have bounded runtime validation; installation/offline/store signing remain separate. Built UI patterns are in [DESIGN.md](../DESIGN.md), delivery costs in [package size and runtime](distribution/size-and-runtime.md), and support boundaries in [platforms](platforms.md). Seek-aware ranges and configurable bounded download buffers are implemented. A storage blocking executor, durable transfer recovery, SAF and Apple/store adapters remain extensions. Dynamic executable plugins are excluded from store baselines.

Future [network-address recommendations](network-selection.md) sit beside host lifecycle through platform network snapshots/events and a separate selector. Recent connections are one signal alongside explicit choice, confirmed hotspot state and verified successful use. Recommendations use the actual port and change displayed URLs without migrating a live listener. The current host enumerates IPv4 LAN addresses at start; platform classifiers, change subscriptions and successful-use feedback remain pending.

`SharingAddresses` renders a primary QR/address before a native `details` disclosure
of secondary addresses. It deduplicates candidates, excludes local-only/unspecified
addresses from QR selection and retains a valid session choice across input ordering
changes. A removed choice falls back and is forgotten. Manual switching updates only
presentation; native open/copy retains active-session authorization. The enlarged
native HTML dialog closes before restoring focus. QR modules and their quiet zone
stay static. Startup adds three decorative CSS pixels for a bounded 1.22-second
signal, cancelled at readiness and disabled for reduced motion; it creates no timer
or dependency and never gates service operations.
