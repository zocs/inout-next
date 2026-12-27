# Requirements

Preview.6 source fixes Unix large-folder startup, moves initialization off the runtime thread, remembers native folder choices and defaults desktop sharing to LAN/QR. Android adds user-initiated external folder authorization and native selection; build100008. Ubuntu18.04/glibc2.27 service compatibility is verified separately from Tauri/WebKitGTK desktop support. See [preview.6](distribution/preview-0.1.1-6.md) for per-platform packages, signing and runtime limits.


Previous build checkpoint: [0.1.1-preview.5](distribution/preview-0.1.1-5.md) adds the frosted connection UI and locally built Intel macOS/iOS ARM64 plus Linux/Android ARM64 artifacts. Android and iOS artifacts are unsigned; compilation, package inspection and actual device/installation validation remain separate. See the release guide for exact scopes.

Status: experimental 0.1.1 source, 2026-12-19; current
[preview.4](distribution/preview-0.1.1-4.md) includes signed Android direct and
Intel/Apple Silicon macOS packages; [desktop preview.1](distribution/preview.md) and [Android foreground preview.2](distribution/android-preview.md) retain their separate earlier packages and usage scopes. App display name: **inout**; repository/distribution slug: **inout-next**. Display branding is configured independently in `product.json`. Current build/runtime readiness is recorded in [platforms](platforms.md), delivery costs in [package size and runtime](distribution/size-and-runtime.md). Android physical arm64/16 KiB/network acceptance and iOS device/security-scoped/store acceptance remain pending. No stable release is published yet.

## Product goal

One device starts a Rust HTTP file service for a chosen desktop directory or the mobile hosts' app-private storage. Other devices browse and manage its files through a modern Next.js interface without installing an application. The final application uses a Rust-rendered native GUI; Next.js is the HTTP/browser manager. Current CLI/Tauri/Android compositions remain transitional while [native renderer evaluation](native-gui.md) proves the required targets and input/accessibility behavior.

## Experience carried forward

FileInfra supplies experience in native lifecycle, authentication, offline tools, Android notifications/tiles, signing, portable packaging and honest compatibility verification. The archived inout-tauri shows why bundled executable discovery, writable-directory execution and incomplete Android storage integration need redesigned boundaries. The new project implements its own service instead of retaining dufs.

Retain a configurable dot-matrix product wordmark and a smooth, lightweight startup presentation. Performance and cross-platform behavior guide the module contracts: readiness releases controls immediately, reduced motion is respected, and branding introduces no downloaded font, per-dot animation loop or artificial startup delay. Display names can change while package, resource, upgrade and signing identities remain explicit.

Initial readiness includes usable authentication, native setup and connection-error recovery, rather than requiring sharing to be active. Escape can dismiss the waiting presentation without stopping the service. Navigation and Start/Stop must not replay it, and cleanup must not retain startup timers/listeners. Visual removal follows computed CSS transition durations/delays with a one-second ceiling, never blocking ready controls; initial/live reduced motion ends cleanup immediately at readiness. Measure real native frame times before asserting device-level smoothness.

CLI/native startup defaults to 5050, retries only address-in-use failures across at most 20 consecutive ports without overflow, reports its actual listener and retains that port for the next native start. Planned connection improvements retain this automatic consecutive-port fallback and improve the default sharing address. [Network and QR requirements](network-selection.md) combine explicit user choice, confirmed hotspot state, recent physical-network changes and actual successful use, with conservative handling of VPN/virtual/unknown interfaces. Recommendations change presentation rather than the running listener, use its actual port and require separate platform and two-device validation. The current host implements address opening/copying and independently decoded
LAN QR generation with manual address selection. Network classification, event
subscriptions and automatic recommendation remain pending.

## Initial functional requirements

Keep the default UI focused on state and actions. Storage, port and detailed
lifecycle instructions belong in a keyboard-accessible sharing-help disclosure;
foreground restrictions, actionable errors and the key requirement for deletion
remain visible. Start/Stop precedes settings without an overlay. Frosted surfaces
use readable foregrounds, bounded header/dialog blur and clear opaque fallback
under increased contrast/reduced transparency or unsupported blur. File rows and
QR modules must stay sharp and static. The browser manager avoids repeating product,
folder and storage descriptions and retains transfer limits/error guidance.

Current preview.5 connection UI presents a static, larger QR and explicit primary
address before secondary actions. Secondary network/local addresses are collapsed;
users can expand and choose a primary address with a labeled keyboard/touch control.
Valid selections survive address ordering changes in the active UI session. Removed
selections fall back to an available address and are forgotten. The QR uses the actual
URL/port without credentials. A modal enlarges it and restores focus after closing.
This selects presentation only; current native address snapshots do not subscribe
to interface changes or classify network types. A finite three-pixel startup signal
adds no readiness delay and is disabled under reduced motion. Native launch artwork
and target-device animation performance remain separate work.

- Browse directories with relative paths, names, file sizes and modified times; do not expose the absolute host root.
- Stream file downloads through native browser links. Provide HEAD, full GET, single byte ranges, suffix/open-ended ranges, empty files and unsatisfiable ranges.
- Stream bounded uploads to staged files. Publish only on completion, clean abandoned staging files, and reject destination collisions without overwriting existing data.
- Create directories; rename/move entries where the provider supplies exclusive moves; copy files; delete files and explicitly confirmed recursive directories. The UI must follow the actual file/directory move/copy capabilities.
- Provide clear server errors for authorization, invalid paths, collisions, missing files, unsupported moves, limits and I/O failures.
- Allow read-only operation. Upload, directory creation, rename/move/copy may be explicitly enabled without an access key. Published-entry deletion requires both its independent permission and authentication with a configured key. Support same-origin HttpOnly sessions for browser download links and bearer authorization for API clients; check supplied browser Origin on public mutations too.
- Keep list/download/upload/general-management/rename/delete permissions distinct. Application-owned updates atomically publish permissions and authentication with an expected revision, affecting subsequent admissions while admitted streams/provider operations retain their snapshot. Permission-only changes retain sessions; key rotation invalidates old credentials for new requests. Native live settings and uninterrupted browser ownership across authentication transitions remain required integration work.
- Show a responsive file manager, keyboard-accessible controls, actual permissions and an upload queue with cancel/error/finalizing states. Keep all delivered assets local.
- The HTTP manager supports English, Simplified Chinese and Traditional Chinese, with a system-language preference and Slate/Indigo, tangerine, ocean and berry themes. Validated preferences use product-independent browser storage keys and remain usable if storage is denied. Changes preserve folder navigation, search, selection, management inputs, dialogs and queued/in-flight transfers. Known API errors are localized; unknown provider details, file names, paths and custom product descriptions remain data.
- Explicit Chinese script tags take precedence over system-language region hints. Unrepresentable modification timestamps show localized unavailable metadata without interrupting browsing. A lost upload response must retain the instruction to refresh and check whether the file was saved before retrying; transport failure does not prove that publication failed.
- Failed folder navigation must show an explicit recoverable failure without actionable rows from another path. Selection and sharing changes need accessible state acknowledgment and preserved user-action focus. Configurable long names must fit beside mobile access controls, and form boundaries need at least 3:1 adjacent-surface contrast.
- Explicit Clear selection must restore focus to the control that selected the file or folder, with a stable current-folder fallback if that control is unavailable. Passive listing reconciliation and management-driven clearing must not move focus to an earlier selection control.
- Explicit inline/dialog cancellation must return keyboard focus to a surviving opener. Successful management operations, notice dismissal and finished-history clearing need an appropriate surviving task destination. Failed operations keep actionable forms, and an async completion must preserve unrelated focus that the user deliberately chose while waiting.
- Native reload must display actual running network/port/permission settings and whether a key is configured, without returning or persisting that key. Selection-associated actions must remain adjacent to the inspector even with long transfer history.
- A hidden native diagnostic entry uses five app-name activations within five seconds and remains keyboard accessible. It adds temporary validated download-buffer tuning and a bounded read-only local test. Hidden discovery does not grant authority: every diagnostic command remains restricted to the active application's main native window, with no HTTP tuning endpoint.
- Android's first preview shares only app-private files. Materialized raw web assets and their bounded integrity index stay separate from the shared root. Uploads from another device persist across stop/restart and Activity recreation; clearing app data/uninstalling removes them. Folder picking, local file import and a local manager are unavailable.
- Mobile host capabilities explicitly describe private storage, unsupported folder/manager actions and platform lifetime; native code enforces them. Android service ownership keeps an active session through Activity suspension/recreation. Notification Stop, task removal and timeout cancel it. iOS and the published Android foreground preview stop on suspension. Returning never automatically restarts a stopped session.

## Modularity and renaming

Native status refresh must not rerender an unchanged host, overlap slow
queries, or query while the page is hidden. Return reconciles actual service
state, including notification Stop. Polling cannot delay explicit Start/Stop
or replace a newer action result with an older reply. Mobile Start/Stop uses
content width and at least a 48px touch height.
Explicit theme changes apply before paint, avoid cross-palette button
interpolation and restore ordinary hover/press transitions afterward. They
preserve inputs, service state and valid preference identities. Emulator frame
sampling must record APKs/environment and distinguish evidence collection from
a frame-rate acceptance pass.

- `product.json` retains six public fields: display name, distribution slug, description, version, application ID and repository URL. A sync command updates generated frontend/desktop/distribution metadata. Stable code identifiers do not contain the brand.
- `config/native-identity.json` separately owns the associated application ID, stable native installation name and explicit WiX upgrade UUID. Tauri `productName` must use that installation value; window titles, browser/API labels and portable archive names follow display branding. A display-name change preserves Debian package/resource and NSIS install/registry identity. System installation labels remain stable until an explicit migration.
- The native identity must match the product application ID; invalid/missing/mismatched configuration must fail before changing generated consumers. Installation-name/application-ID/upgrade-code changes and signing continuity require a deliberate migration with platform verification.
- Domain models have no Axum or native-platform dependencies. Storage is accessed through an interface; the first provider uses filesystem directory capabilities.
- HTTP features register descriptors and routes. The initial modules are `files`, `uploads` and `manage`; enabling/disabling them controls actual routes and reported UI capabilities.
- The web application uses a module registry and slots for views, toolbar contributions and panels. Module code consumes shared contracts, not another module's private implementation.
- CLI and native hosts consume the same Rust service lifecycle interface. Extract renderer-independent controller/runtime contracts before extending the final GUI; domain/storage/HTTP code must not depend on the GUI toolkit. Android storage/background adapters belong behind native/provider interfaces.

## Data and transfer constraints

Early request-body rejection must advertise HTTP/1.x connection closure so
subsequent operations do not reuse a socket with unread upload data. Do not
drain an untrusted body merely to preserve connection reuse; omit
connection-specific headers on HTTP/2.

Reject root mutation, parent traversal, absolute/drive/UNC paths, NUL/control bytes, invalid portable names and access to internal staging names. Windows reserved COM/LPT device stems include ASCII 1–9 and superscript ¹/²/³, also with extensions, mixed case or nested components; ordinary Unicode and COM10/LPT10 remain valid. Contain symlinks with directory capabilities and reject symlink sharing in the initial provider. Source and destination are both checked. Writes do not implicitly replace existing files. Cross-volume moves return an explicit unsupported/error response; file copies use staged publication.

The filesystem provider reserves case-insensitive `INOUTTMP`, legacy `.inout-stage-*` names and conservative DOS short-name alias patterns. Empty internal containers persist so finishing one upload cannot detach another upload's acquired directory. Cancellation/error removes unpublished files; public listings hide the reserved containers. An otherwise-empty user folder remains removable nonrecursively. Process/OS crash recovery is a separate requirement.

Public web resources must be isolated from the actual provider's shared storage, including filesystem aliases, and remain immutable for the server lifetime. The initial filesystem snapshot is bounded to 128 MiB, 10,000 files and depth 128, with Unix hard-link/ancestor checks and bounded Linux mount-topology checks; Windows retains a100,000-entry shared scan. Unknown providers reject web assets by default. Provider injection must never open the configuration's advisory `root` path.

Stopping cancels the whole request future, including body extraction, provider calls, copies and range positioning. Explicit stop drains tracked requests within two seconds or returns a shutdown error. Providers own their operations and release them when futures are dropped; detached writes and permanently blocking polls violate that contract.

The service supplies process-local transfer observations bounded to 1,024 active and 200 terminal records, without evicting admitted active work or running a sampler. Stream-body leases span GET response lifetime; upload publication is reported only after storage success. Served bytes do not prove recipient saving or durability. Successful opaque copies use a known published size when supplied; unknown-size copies remain explicitly unmeasured.

The intended application confirms explicit transfer cancellation, page/application close and Stop when they interrupt work. View recreation, theme/language changes and permission edits must not own cancellation. Android Service ownership now retains sharing across Activity suspension/recreation. Cancellation confirmation, browser authentication transitions and complete Stop/close flows still need work. Durable resume/crash recovery, native history/safe-open, single-file/common-directory sharing and browser previews remain separate milestones.

Download buffers accept 16–128 KiB in 16 KiB increments and default to 128 KiB after a bounded buffer comparison. Capture the setting once per request; existing downloads retain their starting buffer. Filesystem ranges position on the original opened object without reopening a pathname, while asynchronous read-only providers retain a bounded forward-read fallback.

Diagnostic tests use only the active service's IPv4 loopback address and actual port, normal authorization and protected-file checks. A HEAD plus 1/2/4/8 nonempty single ranges reads at most the first 64 MiB without saving content. Permit one test at a time, validate response ranges/lengths, reject settings changes during a test and bound the whole test to 30 seconds. Cancel, disable, Stop, exit and dropping the future release owned connection/request work without holding lifecycle locks across network awaits. Close/Stop restore defaults. Diagnostic status/results contain no key or absolute path; no telemetry, background sampler or Node/Python runtime is added.

Diagnostic UI replies, notices, errors and finalizers must belong to the current service session/action. Stop/restart releases obsolete controls; a late completed reply cannot restore an old buffer/sample or unlock a newer action. Cancel/Close must preserve the current action's cancellation and focus behavior.

Default upload limit is 2 GiB, configurable. The initial release promises continuous streamed upload, not resumable sessions. Resume requires a later persisted-offset/session protocol with concurrency and crash-recovery verification. Preview, archives, WebDAV, recursive indexing and arbitrary native plugin loading are separate milestones.

## Platform targets

Android background sharing requires an explicitly started, non-exported native
foreground service, its declared data-sync type, user-visible Stop, timeout
handling and listener cleanup. Notification denial must not silently change
server permissions. Address opening/copying accepts only current session
addresses, and QR codes exclude keys. Current source implements these contracts;
emulator and physical runtime results remain distinct.

The existing Tauri target results apply to transitional previews. A new renderer independently verifies Windows i686 on a real 32-bit OS, Linux compatibility, macOS architectures, Android minimum/current OS and iOS. Slint's API26 mobile floor must not silently replace the API24 goal; egui's GameActivity/AccessKit and custom iOS host are separate gates. Native startup, actual presented frames, CJK fonts/IME, idle/energy and total package/GPU/process costs follow the [evaluation protocol](native-gui.md).

- Windows x86/x64: core and Tauri builds; portable delivery needs correct-architecture WebView2 and actual moved-folder/offline tests.
- Linux x64/arm64: standalone service and desktop packages. Ubuntu 18.04/glibc 2.27 compatibility is an independent headless target; Tauri GUI needs a separate WebKitGTK compatibility decision.
- macOS Intel/Apple Silicon: core and Tauri, followed by real packaging, signing and device checks.
- Android API24+ is the declared minimum, with compile/target36. The published initial arm64 APK is foreground-only; current source adds private-storage sharing with a native dataSync foreground Service and notification Stop. Current runtime results remain separate from earlier API36 x86_64 checks and physical arm64, actual16 KiB operation and API24 runtime. SAF, tiles and production/store signing remain milestones.
- iOS 15+ has a transitional private-storage foreground composition with a statically linked simulator build and actual native-control tests on iOS 26.5/x86_64. Security-scoped folders, minimum/current physical devices, IPv6, VoiceOver and signing remain independent milestones.
- Modern Next browser requirements apply. A basic page for old Chromium/WebViews is a separate compatibility milestone.

## Store distribution requirements from the start

Google Play, F-Droid, iOS/iPadOS App Store and Mac App Store are planned distribution channels with separate [dated requirements and gates S1–S7](distribution/store-readiness.md). The current 2026-11-14 official-source record is a baseline to recheck before a candidate; it is not store acceptance.

- Preserve stable application/Bundle IDs independently of display branding. Android `versionCode` and Apple build numbers must be explicit and monotonic, including same-version previews and any ABI/channel variants; they belong to native/distribution configuration, preserving the six-field public Product model.
- Keep app-signing keys, Play upload keys, aliases, certificates, API keys and provisioning profiles independent of names/slugs. Evaluate reproducible upstream-signed F-Droid APKs before choosing cross-channel signing; default F-Droid signatures do not prove same-ID upgrade compatibility. Store signing credentials and generated bundles stay out of Git.
- Android uses SAF/user-selected directories and app-private storage by default. Required permissions, safe publication and move/copy capabilities must reflect actual provider guarantees. A SAF URI is not converted into a permanent unrestricted host path.
- Android native Service owns sharing independently of Activity/WebView, with user initiation, visibility, Stop and actual foreground-service type/prerequisites/timeout handling. The current Play target floor is API36; API24 remains a separate minimum-runtime goal. Android17+/target37 local-network permission behavior needs a version-aware adapter, without requesting that new permission prematurely on target36.
- Validate every Android native library's ABI and 16 KB ELF/RELRO/package alignment plus actual 16 KB device operation; SDK/NDK version or a successful Tauri build alone is insufficient.
- iOS sharing follows allowed foreground/finite lifecycle behavior; do not promise an indefinite generic HTTP server in the background. Use security-scoped document grants, IPv6-only verification and current Apple SDK/deployment requirements.
- Mac App Store has a separate signed/sandboxed profile with selected-directory/bookmark scope, necessary network entitlements and actual `.app`/`.pkg` verification. A direct-distribution DMG does not establish sandbox/store compliance.
- Build static Next assets and Rust/native code from the same public source/locks in the F-Droid recipe. Commit required native source/generator inputs, document accepted build-tool origins, complete licence/SDK/asset obligations and run a real clean-environment fdroidserver build before proposing inclusion. Attempt APK reproducibility and retain actual byte differences; it is encouraged rather than universally required by F-Droid.
- Maintain the [privacy data inventory](distribution/privacy-data-inventory.md), publicly accessible policy/contact and in-app access, applicable store forms and accurate Apple privacy manifests/SDK signatures. Local sharing and user-initiated transfer do not automatically imply identical no-collection answers across stores. Current HTTP is unencrypted; complete appropriate transport/pairing/revocation work before claiming secure store distribution.
- Store modules use compiled composition and bundled static assets; no downloaded executable plugins/service binaries or remote scripts that change native functionality. Store-specific integrations stay outside domain/storage/HTTP layers, with a complete freedom-preserving build for F-Droid.
- Complete applicable account verification, Play closed-test requirements, TestFlight, real device/reviewer flows and store media. Record each separately from CI; keep every channel's future builds in the existing single queue.

## Acceptance and maintenance

The [0.1.1 preview](distribution/preview-0.1.1.md) passes six main CI stages and
a separate iOS 18.6/x86_64 build/install/three-case functional suite. These
checks establish the recorded simulator/package scope; physical devices,
minimum-runtime coverage, signing and store acceptance remain open.

Current Android preview/direct channels also pass API36 emulator tests for
native address actions, background status/Range access, notification Stop,
restart persistence and incomplete-upload cleanup. This is separate from
physical ARM64, real16KiB, minimum OS and permission-denial/power-policy tests.
The 0.1.1-preview.4 direct ARM64 APK/build100006 verifies with FileInfra's certificate under
its independent canonical package; older preview data/signing remain separate.

The first runnable milestone must pass domain/storage/API tests, real streamed hash verification, actual browser CRUD/upload/download interaction, brand substitution, disabled-module behavior, and clean production builds. CI must test supported host systems and build declared artifacts. Native and compatibility status is tracked independently.

Current implementation includes the CLI, real storage/HTTP modules, static file manager, desktop controller and Android private-storage host with native dataSync ownership. Earlier Android checks use actual Kotlin/filesystem resources, locked target builds, package inspection and installed release-APK HTTP/browser/lifecycle tests on an API36 x86_64/4 KiB emulator. The existing desktop target CI and matched core comparison remain separately recorded; [measured results](distribution/size-and-runtime.md) include memory costs and sampling limits. Windows native directory selection, manager, supported writable operations and shutdown have bounded earlier runtime validation. Store gates, directory copy, Windows moves, SAF, physical Android/16 KiB/Wi-Fi, iOS physical-device/scoped/signing acceptance, resume, offline Windows WebView2 and Ubuntu18.04 remain milestones; [platforms](platforms.md) distinguishes compilation, execution and installed/device/signing readiness.

Apple build/test commands and current limits are in [the Apple source guide](distribution/apple-preview.md). The default neutral palette references Radix Slate/Indigo; grouped controls and adaptive columns follow the SwiftUI/shadcn guidance in [DESIGN.md](../DESIGN.md), while preserving accessible focus, touch targets and preference identity.

Every major update must update affected public product documentation and retain detailed handoff/validation/review records locally under ignored paths. Public docs contain usage, architecture, current limits, roadmap and concise measured facts. All status claims require evidence; a scaffold or cross-compilation alone does not establish production readiness.
