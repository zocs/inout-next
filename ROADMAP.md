# Roadmap

Preview.6 source fixes Unix large-folder startup, moves initialization off the runtime thread, remembers native folder choices and defaults desktop sharing to LAN/QR. Android adds user-initiated external folder authorization and native selection; build100008. Ubuntu18.04/glibc2.27 service compatibility is verified separately from Tauri/WebKitGTK desktop support. See [preview.6](docs/distribution/preview-0.1.1-6.md) for per-platform packages, signing and runtime limits.


Previous build checkpoint: [0.1.1-preview.5](docs/distribution/preview-0.1.1-5.md) adds the frosted connection UI and locally built Intel macOS/iOS ARM64 plus Linux/Android ARM64 artifacts. Android and iOS artifacts are unsigned; compilation, package inspection and actual device/installation validation remain separate. See the release guide for exact scopes.

Current public checkpoint: [0.1.1-preview.6](docs/distribution/preview-0.1.1-6.md),
2026-12-28. Next priorities are repeatable scrolling profiles and targeted UI
improvements, physical Android upgrade/background/battery validation, and
Apple Silicon execution. The [documentation index](docs/README.md) separates
current packages, historical evidence and remaining platform/store gates.

## 1. Independent modular foundation — experimental preview

- Rust domain, capability-based storage, HTTP modules and CLI with shared lifecycle.
- Static Next.js file manager with authentication, browsing, streamed uploads/downloads and capability-aware management.
- Replaceable display branding, stable native identity and compiled feature/provider interfaces.
- Single-word **inout** display name, reusable dot-matrix wordmark and readiness-driven startup with reduced-motion support.
- Tauri desktop host with native directory selection, isolated manager and controlled start/stop.
- Bounded 128 KiB default download streaming, same-handle filesystem ranges and temporary native-only diagnostic tuning/tests.
- Real filesystem/browser tests, transfer hashes, identity/resource verification and serial Linux/Windows/macOS CI.
- Public API, architecture, design-system and distribution documentation.

These foundations are implemented. [Desktop checkpoint c004d68](https://github.com/zocs/inout-next/actions/runs/43649949553) passes all five serial targets and inspection of five CLI ZIPs/six native packages against its tested export, alongside the recorded core comparison and streamed/relocated checks. The Android extension adds private-host, Kotlin/index, real package and emulator HTTP/browser/lifecycle coverage described below. Current 0.1.1 source is experimental; target/device/offline/store readiness remains separate.

The earlier localization/live-policy source checkpoint also passes [six-target serial CI at abeabd1](https://github.com/zocs/inout-next/actions/runs/43744797175). Its five server ZIPs, six transitional desktop packages and unsigned arm64 APK are inspected against the exact 36-resource export. This verifies the source checkpoint; selected-renderer/device and release milestones below remain open.

## Native renderer migration

Next.js remains the HTTP/browser manager. The final app uses Rust native rendering; current Tauri packages remain transitional previews.

- Complete [egui/Slint/Iced feasibility gates](docs/native-gui.md), retaining egui first under API24/permissive-distribution goals and Slint as the documented mobile/declarative alternative. The Linux comparison is exploratory; no toolkit is adopted yet.
- Extract the application controller/runtime from Tauri before final GUI/live-permission work. Keep Tokio, storage/providers, pickers/grants, branding, diagnostics and native lifecycle behind independent contracts.
- Prove selected-renderer Windows i686/real 32-bit OS, Android GameActivity or Slint API26 decision, Chinese input/TalkBack/16 KiB and a native iOS host/VoiceOver path.
- Preserve pixel branding, native localized themes and confirmed Stop/close/cancel, with actual presentation/input/idle/energy and relocated-package measurements.

## Apple source validation

The transitional macOS source builds app/DMG packages and passes exact-resource,
system-library, relocated-window and native-exit checks on an Intel macOS host.
An iOS 15+ private-storage foreground host now builds with a static Rust archive
and passes three real native-control tests on an iOS 26.5 x86_64 simulator.
Uploads/downloads/ranges, keyed management, Home/manual restart and Stop cleanup
are covered. CLI/native port 5050 and bounded consecutive-port fallback are implemented.

[Apple build/test guidance](docs/distribution/apple-preview.md) separates these
results from physical devices, scoped documents, IPv6, minimum OS, VoiceOver,
signing and store acceptance. Full macOS UI automation needs OS authorization;
its bounded launch probe does not replace picker/manager interaction. An iOS CI
stage is configured after the serial macOS matrix. The separate Intel fallback
[CI run](https://github.com/zocs/inout-next/actions/runs/49889938701) passes iOS
build/install/three tests for preview.1; preview.4 has separate local iOS26.5 results.
The final Rust-renderer selection remains independent.

## 2. Desktop distribution and compatibility

- Actual Linux/macOS GUI, installation and device verification after current native target builds.
- Windows32bit operating-system verification, installation/uninstall/upgrade and signing.
- Separate human-visible native installer/package labels from stable resource/install identities, with emitted-package and installed-upgrade checks before changing the retained `Inout Next` labels.
- Offline Windows WebView2 distribution with explicit runtime/architecture requirements.
- Reduce Linux native runtime-packaging cost while retaining required libraries and truthful compatibility.
- Safe Windows move/rename and directory copy where storage guarantees permit them.
- LinuxARM64 runtime and an explicit Ubuntu18.04/glibc2.27/WebKitGTK compatibility strategy.

## Connection experience

Current preview.5 presentation uses frosted materials, concise states and a
sharing-help disclosure. Start/Stop precedes settings instead of floating over
them. Validate material rendering and energy on target WebViews/native devices;
browser blur/contrast fallback checks do not establish device performance.

Preview.5 source now puts the larger QR/primary address first, collapses secondary
addresses and supplies explicit primary switching and an enlarged scan view. The
finite pixel startup signal preserves immediate readiness and reduced motion.
Platform launch-screen artwork, renderer continuity and physical motion/scan
validation remain open; these source changes do not update preview.4 artifacts.

- Preserve bounded consecutive-port fallback, actual-address display and the preferred port for the next start, with controlled app-owned shutdown.
- Retain implemented address open/copy and manually selected LAN QR; add modular
  [sharing-address recommendation and network events](docs/network-selection.md): explicit user choice, confirmed hotspots, recent network changes and successful remote transfers, with stable fallback and simple connection labels.
- Verify interface classification, network events and permission degradation independently on each platform, followed by real two-device scanning/transfers; new VPN/virtual interfaces must not displace ordinary LAN connections automatically.

## 3. Android integration

Preview.4 retains compact floating actions and refresh improvements, and
reduces theme-change emulator p95 by about61% through less repeated painting.
Four optimized packages and both API36 functional suites pass; the direct ARM64
package is signed. Scroll optimization remains open after variable measurements;
physical frame-rate/battery and installed-upgrade tests remain separate.

Current source implements native foreground-service ownership, notification
Stop and timeout cleanup; Home no longer stops an owned session. Address
open/copy/QR controls and compact mobile settings are implemented. Both APK
ABIs build. Both channels pass API 36 emulator tests for address actions,
background access, notification Stop, persistence and incomplete-upload cleanup.
The direct ARM64 APK verifies with FileInfra's retained certificate. Remaining
gates include physical background behavior, installed upgrades/store signing,
power policies and SAF/local import/manager work.

The first Android composition is [v0.1.0-preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.2), with a [foreground-sharing guide](docs/distribution/android-preview.md), separate from the completed [desktop prerelease](docs/distribution/preview.md). It shares app-private files with another device's browser, retains the existing Rust authorization/storage modules and exposes capability-aware native controls. Home/root Back stops sharing; resume requires explicit Start. Raw packaged web resources are integrity-checked outside the shared root. Optimized arm64 package inspection and API36 x86_64/4 KiB emulator execution are separate from physical-device acceptance.

The signed arm64 delivery is 15.39MiB and comes from [six-target serial CI at 4dd4b51](https://github.com/zocs/inout-next/actions/runs/43704226914), with its own guide and download checksums. The release tag adds documentation without changing the tested application files.

Remaining Android milestones:

- Extend the passing API36 emulator Service/recreation checks to physical devices and minimum/current Android versions.
- Validate user-started sharing, notification denial/Stop and platform timeouts across minimum/current Android versions.
- SAF directory selection and local import/export/manager UX, retaining the implemented app-private storage and truthful provider publication/move capabilities.
- API24 minimum-runtime goal, current Play submission target and version-aware local-network permissions.
- Physical arm64 and real16 KiB operation, two-device Wi-Fi, minimum/current OS and modern System WebView checks; AAB/store packaging beyond the inspected direct APK.
- Repeatable clean-source web/Rust/Gradle builds, explicit versionCode, permission revocation and signing-channel continuity.

### iOS/iPadOS preparation

The 0.1.1 preview's separate Intel CI passes iOS 18.6 simulator build,
installation and three native functional cases, reusing the main CI's tested
export. Hosted arm64 runner capacity blocked the original iOS stage;
ARM64/physical-device runtime remains open.

The private-storage foreground composition passes iPhone and iPad simulator
functional tests; an unsigned ARM64 device package also compiles. Remaining milestones:

Prolonged iOS simulator automation remains an open gate after control/focus
failures following 23 passing cycles; the macOS CLI completes its five-hour run.

- Adapt security-scoped documents and explicit foreground/allowed finite sharing, interruption, cancellation and manual restart.
- Prepare current Apple SDK/deployment, local-network/IPv6 and privacy-manifest requirements with stable identity and independent build numbers.
- Build/sign an archive and perform minimum-runtime, TestFlight and physical-device checks when the required devices and signing setup are available. No iOS artifact is currently released.

## 4. Transfer reliability and optional modules

Early request-body errors now advertise HTTP/1.x connection closure, allowing
fresh-connection operations without draining untrusted upload data.

Current source supplies atomic Rust permission/key updates, independent rename/delete authorization and bounded process-local transfer observations. Already-admitted bodies/provider work retain their policy. The HTTP manager has English/Simplified/Traditional catalogs and four themes; language/theme changes preserve task state. Existing release packages precede these source updates.

- Integrate native live settings and browser ownership across permission/authentication changes without cancelling admitted transfers; retain the mounted-module availability boundary.
- Add confirmed cancellation/close/Stop and native transfer history/safe-open, single-file/common-directory sharing and configurable browser previews. Durable resume and crash recovery require persisted protocols beyond the current process-local ledger.

- Extend matched core buffer/range measurements to physical LAN, slow clients, real disks and target devices; keep runtime tuning bounded and optional.
- Persistent resumable uploads, cancellation/retry/crash recovery and multi-GiB/slow-client/concurrency measurements.
- Archives, previews, editor and search through independently registered modules.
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
