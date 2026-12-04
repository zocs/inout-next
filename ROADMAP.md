# Roadmap

## 1. Independent modular foundation — experimental preview

- Rust domain, capability-based storage, HTTP modules and CLI with shared lifecycle.
- Static React file manager with authentication, browsing, streamed uploads/downloads and capability-aware management; current source uses Vite, while released previews retain Next.js builds.
- Replaceable display branding, stable native identity and compiled feature/provider interfaces.
- Single-word **inout** display name, reusable dot-matrix wordmark and readiness-driven startup with reduced-motion support.
- Tauri desktop host with native directory selection, isolated manager and controlled start/stop.
- Bounded 128 KiB default download streaming, same-handle filesystem ranges and temporary native-only diagnostic tuning/tests.
- Real filesystem/browser tests, transfer hashes, identity/resource verification and serial Linux/Windows/macOS CI.
- Public API, architecture, design-system and distribution documentation.

These foundations are implemented. [Desktop checkpoint c004d68](https://github.com/zocs/inout-next/actions/runs/43649949553) passes all five serial targets and inspection of five CLI ZIPs/six native packages against its tested export, alongside the recorded core comparison and streamed/relocated checks. The Android extension adds private-host, Kotlin/index, real package and emulator HTTP/browser/lifecycle coverage described below. Current0.1.0 is experimental; target/device/offline/store readiness remains separate.

The earlier unreleased localization/live-policy source passes [six-target serial CI at abeabd1](https://github.com/zocs/inout-next/actions/runs/43744797175). Its five server ZIPs, six transitional desktop packages and unsigned arm64 APK are inspected against the exact 36-resource export. That run precedes host extraction and the Slint trial; selected-renderer/device and release milestones below remain open.

## Native renderer migration

Compact permission-preset focus borders now stay inside their rows, preserving desktop density. Production-AppWindow pointer/arrow-key containment and contrast checks pass; actual device/font/renderer checks remain part of the native adoption gates.

The static browser manager remains the HTTP interface for other devices; its build direction is under [Technology direction](#technology-direction). The final app uses Rust native rendering; current Tauri packages remain transitional previews.

- Evaluate **Slint first, egui as the fallback** through the [native feasibility gates](docs/native-gui.md). Switch on an unresolved required-target, accessibility/distribution or matched-performance failure; an untested platform alone does not establish failure. Iced remains documented for comparison. No toolkit is adopted yet.
- The renderer-free `share-host` controller, diagnostics and session are extracted. The opt-in Slint desktop trial has real setup/addresses, current-run receipts, three languages/four themes, native branding and confirmed Stop/close. Its two-worker Tokio bridge bounds commands, coalesces progress and preserves command-completion identity.
- Current unreleased source adds authored controls, system/light/dark appearance, common-directory shortcuts, labelled connections, URL-only QR and per-user preferences without key persistence. GUI release builds require and embed the static export. The browser manager adds bounded text/image/media previews and a labelled permission summary; directory actions, stale replies and explicit content refresh have regression coverage.
- [CI at da7a770](https://github.com/zocs/inout-next/actions/runs/45864654594) passes Linux/browser/package, Android locked-build/unsigned-package, Windows x86/x64 tests/packages/startup and macOS x64 tests/packages. Both Windows targets pass the threaded and independent-process preference regressions for the opened-directory coordination repair. macOS arm64 is cancelled without acquiring a runner because of hosted capacity constraints; complete six-target acceptance remains open. [Platform status](docs/platforms.md#ci) keeps this partial checkpoint separate from historical target results and local GUI checks.
- [Historical serial CI 43844556784 at 3d0e656](https://github.com/zocs/inout-next/actions/runs/43844556784) passes all six jobs, including locked Slint tests, strict Clippy and optimized builds on five desktop targets. Five Slint ZIPs and the CLI/transitional packages are inspected against its exact 36-resource export. This established the desktop compilation gate, including Windows i686; its Windows binaries precede the fallback/input fixes below.
- Windows-only software fallback and native language/theme value actions pass local x86/x64 tests, strict Clippy, optimized builds and actual Windows10x64 startup/file/paused-transfer checks. [CI 44239092778 at d42048d](https://github.com/zocs/inout-next/actions/runs/44239092778) now passes all six serial jobs and inspection of its own CLI/Slint/transitional packages; both exact packaged Windows Slint executables also pass startup, localized choices/theme retention and normal close. The [verification scope](docs/native-gui.md#windows-default-renderer-and-input) retains real32bit OS, standard selection/IME/assistive, installed/offline and presented-frame gates. These trial artifacts have not replaced the published previews.
- The native input-clipboard correction now protects masked/shown key Copy/Cut/PRIMARY while preserving selection, paste and composition. Actual-AppWindow regressions and new Linux X11 clipboard/HTTP-authentication/Rime checks pass; existing CI artifacts precede this correction. Cross-target input acceptance remains open.
- Corrected-source local Rust 1.99.1 all-target checks pass for Linux GUI/headless, Windows MSVC x86/x64 and macOS Intel/ARM64, with a separate Linux optimized build. The new local ZIP contains the previously X11-tested Rust 1.100.0 executable. Compilation and archive inspection retain separate scopes from target input, installed/device acceptance and the unexecuted macOS ARM64 CI job.
- Slint now supplies four independent permission drafts and live Apply, with fixed listener/module availability, key retention, actual policy summaries and compatible explicit preference flags. Compiled native-control and real TCP checks cover draft/focus/confirmation ownership and admitted-upload continuity; [native verification](docs/native-gui.md) keeps their testing-backend scope separate from target-device operation.
- Slint's native composition uses compact desktop controls with Start/Stop after setup inputs and the selected permission consequence. Common folders sits beside the Folder label above the path/chooser row, and the password placeholder states that it may be left blank. Advanced details follow the action; grouped setup, numbered connection steps and an address with adjacent Copy/Open actions fit the tested standard desktop flow. Inline diagnostics and receipts remain available. Neutral light/dark materials use four readable accents; palette inspiration does not prescribe another application's layout. English/Chinese labels distinguish Saved from Sent. Diagnostics uses the existing authorized read-only loopback client, temporary settings and session-owned cancellation; it adds no HTTP control route.
- Complete redesigned-control target/device and distribution checks, platform picker/grant adapters, native OS motion detection, live key changes, Tauri live controls and matched sustained presentation/resource measurements. Earlier local keyboard/Chinese composition, draft restoration and original-upload interruption checks retain their recorded source scope; broader input/assistive and picker-selection acceptance remain open. Keep storage/providers and native lifecycle independent of widgets.
- Prove selected-renderer Windows i686/real 32-bit OS, Android GameActivity or Slint API26 decision, Chinese input/TalkBack/16 KiB and a native iOS host/VoiceOver path.
- Preserve pixel branding, native localized themes and confirmed Stop/close/cancel, with actual presentation/input/idle/energy and relocated-package measurements.

## Technology direction

Rust remains the implementation language for the domain, storage, HTTP and host layers, with axum/hyper/Tokio as the HTTP stack. Transfer cost in this service follows its I/O strategy, storage and the network link rather than the language, so a C/C++, Go or Zig rewrite would discard validated containment, staged-publication and cancellation behavior without a user-visible gain. Framework use stays confined to `share-http`; storage, domain and host layers remain independent of it.

- **Browser manager build.** Current source replaces Next.js with pinned Vite 8.4.1 and React 19.3.1, preserving components, module/slot contracts and DOM/accessibility behavior. Build-time React rendering preserves startup markup and hydrates the same component tree; there is no request-time Node server. The export retains `out/index.html`, `_next/`, development `localhost:3100` and same-origin `/api/v1`, so host, Android and packaging layout contracts stay intact. [Local measurements](docs/distribution/size-and-runtime.md#local-vite-browser-build) retain the original five-file migration and 69.2% reduction in raw JavaScript separately from current six-file and existing Next-built CI/release exports. Native host controls now load separately only at trusted native/development origins; a failed chunk releases startup and offers a localized page-reload retry. Target packages and Android runtime require their own acceptance. A smaller React-compatible runtime, resource-directory rename or lower browser target remains a separate step gated by browser and device checks.
- **Old browsers and WebViews.** The lightweight fallback page under [transfer reliability](#4-transfer-reliability-and-optional-modules) stays the route for old devices, independent of the bundler. Lower bundler targets or legacy bundles need their own device checks before any support claim.
- **Public-asset delivery.** Negotiated gzip and content ETag/304 are implemented for immutable public resources, with original plus retained gzip payloads bounded to 128 MiB. Local HTTP/browser checks verify decoding, HEAD and revalidation; [measurements](docs/distribution/size-and-runtime.md#local-public-resource-delivery) report transfer savings and the separate target-compilation scope. File downloads and allow-listed inline previews retain uncompressed Range behavior. New packages carry the codec notices; current CI/released packages retain their earlier source.
- **Storage I/O.** Filesystem listings and upload setup/write/flush/fsync now use operation-owned blocking jobs, retaining the 64 KiB upload buffer and exclusive publication on the owning future. Cancellation joins in-flight work and cleans unpublished stages; multithread cleanup hands off its worker, while current-thread drop can wait synchronously. [Local checks](docs/distribution/size-and-runtime.md#local-storage-io) cover two-worker responsiveness and actual CLI Stop during disk I/O. Remaining synchronous metadata/mutations and slow removable/mobile storage need separate profiling and target checks; kernel calls have no hard cancellation deadline.
- **Download CPU.** Consider a lower-copy read path only when target-device profiling shows a CPU limit.
- **Delivered size and dependencies.** CLI release symbol stripping and unused HTTP middleware removal are implemented, with a pre-gzip local Linux x64 executable reduction of 28.9% and authenticated transfer/normal-shutdown checks. [Measurements](docs/distribution/size-and-runtime.md#local-public-resource-delivery) include the subsequent codec cost and keep existing packages separate. Evaluate further release-profile settings and dependency changes by measurement.
- **Portability tooling.** Evaluate a static musl CLI and a pinned-glibc cross-link for the Ubuntu18.04/glibc2.27 and LinuxARM64 goals. These change build tooling only and need real target runs.

## 2. Desktop distribution and compatibility

- Run the inspected Slint target packages through macOS/Windows native interaction, relocated/offline operation, installation and device validation; retain the separate accepted local Linux checks.
- Windows32bit operating-system verification, installation/uninstall/upgrade and signing.
- Separate human-visible native installer/package labels from stable resource/install identities, with emitted-package and installed-upgrade checks before changing the retained `Inout Next` labels.
- Validate offline native Windows graphics/runtime packaging and actual 32-bit operation. Transitional Tauri WebView2 delivery has its own runtime/architecture boundary.
- Reduce Linux native runtime-packaging cost while retaining required libraries and truthful compatibility.
- Safe Windows move/rename and directory copy where storage guarantees permit them.
- LinuxARM64 runtime and an explicit Ubuntu18.04/glibc2.27 native graphics/font/runtime strategy, with transitional WebKitGTK limits recorded separately.

## Connection experience

- Preserve bounded consecutive-port fallback, actual-address display and the preferred port for the next start, with controlled app-owned shutdown.
- Extend the implemented [address ordering and QR flow](docs/network-selection.md) with network-change subscriptions, confirmed hotspots, recent physical-network changes and successful-use feedback. Preserve valid explicit choices and conservative labels. Current Linux/Android classification and Slint QR do not establish Windows/macOS interface labels or two-device reachability.
- Verify interface classification, network events and permission degradation independently on each platform, followed by real two-device scanning/transfers; new VPN/virtual interfaces must not displace ordinary LAN connections automatically.

## 3. Android integration

The first Android composition is [v0.1.0-preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.2), with a [foreground-sharing guide](docs/distribution/android-preview.md), separate from the completed [desktop prerelease](docs/distribution/preview.md). It shares app-private files with another device's browser, retains the existing Rust authorization/storage modules and exposes capability-aware native controls. Home/root Back stops sharing; resume requires explicit Start. Raw packaged web resources are integrity-checked outside the shared root. Optimized arm64 package inspection and API36 x86_64/4 KiB emulator execution are separate from physical-device acceptance.

The signed arm64 delivery is 15.39MiB and comes from [six-target serial CI at 4dd4b51](https://github.com/zocs/inout-next/actions/runs/43704226914), with its own guide and download checksums. The release tag adds documentation without changing the tested application files.

Remaining Android milestones:

- Native Service ownership independent of Activity/WebView, extending the implemented Rust library/JNI host.
- User-started, visible and stoppable sharing with correct foreground-service prerequisites/types/timeouts.
- SAF directory selection and local import/export/manager UX, retaining the implemented app-private storage and truthful provider publication/move capabilities.
- API24 minimum-runtime goal, current Play submission target and version-aware local-network permissions.
- Physical arm64 and real16 KiB operation, two-device Wi-Fi, minimum/current OS and modern System WebView checks; AAB/store packaging beyond the inspected direct APK.
- Repeatable clean-source web/Rust/Gradle builds, explicit versionCode, permission revocation and signing-channel continuity.

### iOS/iPadOS preparation

- Adapt security-scoped documents and explicit foreground/allowed finite sharing, interruption, cancellation and manual restart.
- Prepare current Apple SDK/deployment, local-network/IPv6 and privacy-manifest requirements with stable identity and independent build numbers.
- Build/sign an archive and perform simulator, TestFlight and physical-device checks when an Apple build environment/device is available. No iOS artifact is currently released.

## 4. Transfer reliability and optional modules

- Same-FsStore upload/ancestor coordination is implemented: refcounted directory identities block active-ancestor rename/move/removal through owned completion or cancellation cleanup, while reads and unrelated sibling moves continue. Local Linux storage/CLI checks retain their bounded scope. External-process and separate-provider coordination, and target-device acceptance, remain separate work.

Current source supplies atomic Rust permission/key updates, independent rename/delete authorization and bounded process-local transfer observations. Already-admitted bodies/provider work retain their policy. The HTTP manager and Slint trial have English/Simplified/Traditional catalogs and four themes; language/theme changes preserve task state. Slint supplies current-run receipts and confirmed Stop/close with cancellation that preserves sharing. Existing release packages precede these source updates.

- Slint permission Apply is implemented with expected-revision validation and unchanged key/session credentials. New admissions use the accepted policy; admitted requests retain their snapshot. Receiving browsers must reload for updated visible actions; permission broadcasts and automatic context refresh are not implemented. Complete live key controls, Tauri integration and browser ownership across authentication changes while retaining the mounted-module availability boundary.
- The HTTP manager now offers TOP on scrolled file pages, retaining current-folder focus, reduced-motion behavior and active form/transfer state. Left-rail advice uses separate complete paragraphs.
- Extend confirmation to individual transfer cancellation and browser close/authentication flows. Add durable native history/safe-open, single-file sharing and configurable preview policy. Common-directory shortcuts and bounded browser previews now exist; current-run Slint receipts still do not establish persistent history or resume.

- Extend matched core buffer/range measurements to physical LAN, slow clients, real disks and target devices; keep runtime tuning bounded and optional.
- Persistent resumable uploads, cancellation/retry/crash recovery and multi-GiB/slow-client/concurrency measurements.
- Archives, additional preview types/policies, editor and search through independently registered modules.
- Lightweight old-browser fallback and additional storage providers.

## 5. Store candidates

- Follow the dated [store gatesS1–S7](docs/distribution/store-readiness.md) and [privacy inventory](docs/distribution/privacy-data-inventory.md); recheck current policies before submission.
- Complete dependency/SDK/asset licensing and a real F-Droid source build; attempt reproducible upstream-signed APK verification early.
- Verify channel identities, signing versus upload-key roles, monotonic build numbers and real installed upgrades.
- Publish accurate privacy/support materials, required store disclosures, native manifests and transport/pairing/revocation behavior.
- Complete applicable Play testing, TestFlight, target-device/reviewer flows and store media.
- Build a separate Mac App Store sandboxed/signed app/pkg profile; direct DMGs remain a distinct channel.

## Release criteria

Relevant tests, independent review, actual CI/artifact verification, truthful platform limits and current product documentation precede a release. Store candidates additionally require their channel-specific evidence. Target builds and emulator operation do not establish physical arm64/16 KiB/Wi-Fi, old-Linux, offline Windows or store readiness.
