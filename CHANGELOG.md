# Changelog

Preview.3 additionally supplies egui macOS Intel/Apple Silicon application ZIPs. Preserve stable native identity and retained notices; verify architecture/linkage and Intel window launch, with ARM64 execution and signing/notarization still open. Android/Windows/Linux/macOS are the minimum adoption scope; egui Android remains unfinished.

## 0.1.2 preview.3 — egui desktop comparison

Add an opt-in egui/eframe0.38.1 Glow client with Fluent-oriented Home/Settings, folder shortcuts/dialog, Start/Stop, revision-checked permissions, independent address QR, current-run receipts and interruption confirmation. Reuse renderer-free host/support and embedded pages; Slint toolkit features stay disabled. English/session-only settings, missing Tauri workflows and target/runtime validation are explicit. See [scope](docs/distribution/0.1.2-preview.3.md).

## 0.1.2 preview.2 — lightweight native compatibility trials

Publish separate Slint Windows x86/x64 ZIPs without WebView2 and an Ubuntu 18.04-built/glibc 2.27 AppImage. The packaged AppImage passes Xvfb/Mesa launch, actual Start, upload/download and confirmed Stop in an Ubuntu 18.04 container using extraction mode. Windows PE architecture/GUI subsystem and package digests pass; Windows execution remains unverified. Modern Tauri/Android/Apple packages remain unchanged in preview.1. Reject bundled full WebView2 delivery because of its size. egui becomes an active Fluent desktop comparison candidate; renderer adoption and mobile validation remain separate. See [package scope](docs/distribution/0.1.2-preview.2.md).

## 0.1.2 preview.1 — app workflow and portable delivery

Command-line archives now use the cli suffix. Release guidance distinguishes CLI from desktop editions; desktop apps include the service and need no extra CLI package. Existing executable names and package bytes remain compatible.

Add native Home/Settings navigation, system Downloads/shortcuts, read-only selected-file sharing, per-address QR dialogs, bounded private host activity and localized tray lifecycle controls. Raise the configurable default upload ceiling from 2 GiB to 1 TiB; a real 3 GiB integrity/range/clean-stop probe passes. Add opt-in shared clipboard and local QR tools with sharing-page URLs, existing-key authentication, text/revision limits and Stop cleanup. Android updates actual-address notification state and adds a Quick Settings tile with in-process restart or cold-open behavior. Windows adds GUI portable packaging; Linux retains AppImage. Follow Fluent 2/Apple HIG hierarchy, targets and focus guidance. See [preview scope](docs/distribution/0.1.2-preview.md); compilation, native execution and signing remain separate.

## 0.1.1 — 2026-12-28

First regular release. Integrates the renderer-free host and optional Slint trial with current Tauri hosts. Moves the static manager to Vite while preserving resource paths, frosted controls and LAN/QR. Adds previews, permission summaries, return-to-top, compressed delivery, validated mutation receipts and cancellation-owned storage work. Retains folder memory, Unix large-folder startup, Android external grants/background ownership and native/CLI port fallback. Android fixes provider-validated private resources in an immutable bundle before external selection, preserving FUSE sharing without relaxing generic isolation checks.

The [release guide](docs/distribution/0.1.1.md) records packages and verified scope. Slint adoption, devices, installation/upgrades, signing and stores remain independent. Earlier previews retain their artifacts.

## 0.1.1 preview.6 — startup recovery and multi-platform packages

Preview.6 fixes Unix large-folder startup, moves initialization off the runtime thread, remembers native folder choices and defaults desktop sharing to LAN/QR. Android adds user-initiated external folder authorization and native selection; build100008. Ubuntu18.04/glibc2.27 service compatibility is verified separately from Tauri/WebKitGTK desktop support. See [preview.6](docs/distribution/preview-0.1.1-6.md) for per-platform packages, signing and runtime limits.


## 0.1.1 preview.5 — frosted sharing UI and local builds

Current build checkpoint: [0.1.1-preview.5](docs/distribution/preview-0.1.1-5.md) adds the frosted connection UI and locally built Intel macOS/iOS ARM64 plus Linux/Android ARM64 artifacts. Android and iOS artifacts are unsigned; compilation, package inspection and actual device/installation validation remain separate. See the release guide for exact scopes.

## Connection changes included in preview.5

- Refine the host and browser manager with Fluent/macOS inspired frosted surfaces,
  fine boundaries and soft elevation. Limit backdrop blur to the header/dialogs;
  retain opaque surfaces for unsupported blur, increased contrast and reduced transparency.
- Replace repeated onboarding paragraphs with short state labels and an **About
  sharing** disclosure. Keep foreground restrictions, errors and deletion-key
  requirements visible. Move Start/Stop before settings so it cannot cover fields.
- Remove the browser manager's repeated header/sidebar/folder description and
  shorten idle transfer guidance while preserving limits and transfer/error states.

- Put the larger, static QR and explicit primary address before other connection
  actions; add a modal scan view with keyboard dismissal and focus restoration.
- Collapse secondary network/local addresses, deduplicate candidates and provide
  a labeled primary-address action. Keep a valid choice across enumeration changes;
  fall back when it disappears, without changing the listener or exposing a key.
- Add a finite pixel startup signal and brief disclosure feedback, respecting
  reduced motion and immediate readiness. No new motion dependency is added.
- Keep address feedback localized when language changes. The current material/copy
  update passes the static web build, typecheck and all 154 browser cases, including
  keyboard disclosure, reduced-motion/contrast fallback and real transfer flows.
  Screenshot review covers responsive layouts, four Chinese themes, populated file
  lists, address disclosure and QR enlargement. Earlier connection checks passed
  62 core/37 native host tests; this material update changes no Rust code.
- Keep IPv4 snapshots, interface classification/events, physical two-device scanning
  and target-device motion verification as separate limitations. Released
  preview.4 packages retain their recorded behavior.

## 0.1.1 preview.4 — theme switching and emulator performance

[Downloads and scope](docs/distribution/preview-0.1.1-4.md): signed Android
ARM64 direct APK and updated Intel/Apple Silicon macOS DMGs. The final
[same-emulator comparison](https://github.com/zocs/inout-next/actions/runs/50355285103)
reduces theme-change p95 from about220ms to84–86ms and rendered frames from
106–111 to47–48. Scroll remains variable and has no demonstrated gain.
Both Android channels pass functional suites;140 browser/70 tooling cases and
three iOS simulator native cases pass. Intel Mac window/quit is verified;
ARM Mac package/target compilation is separate from target execution.

- Apply explicit theme changes without interpolating every button background;
  restore ordinary hover/press transitions after the new palette is painted.
- Retain the existing memoized QR and compact sharing action.
- Consolidate the documentation index, correct current Android/QR/iOS identity
  descriptions, and distinguish historical package measurements from preview.4.
- Advance Android build code to100006 while retaining version0.1.1 and direct
  package/certificate continuity. Final APK signature and payload are verified.

- Add a same-emulator ABBA comparison for inspected release APKs, recording
  Activity startup, settings/scroll/idle frames, main-process PSS and CPU samples.
- Restore normal animation scale for performance sampling and preserve raw
  diagnostics separately from product documents. See [measurement scope](docs/distribution/performance-testing.md).

## 0.1.1 preview.3 — compact sharing action and quieter refresh

Advance Android build code to 100004 for this direct update, preserving
package version0.1.1 and native package/signing identity.

[Downloads and scope](docs/distribution/preview-0.1.1-3.md): the signed ARM64 APK
and rebuilt Intel macOS DMG include these refinements. All139 browser cases and
[fresh four-package Android CI](https://github.com/zocs/inout-next/actions/runs/50302308959)
pass, including both-channel native functionality and compact button bounds.
Current iOS simulator build/install/three-case tests and macOS resource/relocated
window/quit checks pass; physical FPS/battery and installed upgrades remain separate.

- Restore the mobile floating Start/Stop button to content width with a minimum
  48px touch height, instead of stretching it across the form.
- Skip native host renders for unchanged status, serialize refresh queries,
  pause them while the page is hidden and refresh immediately on return.
- Memoize connection/QR components so unrelated host controls and copy feedback
  do not rerender an unchanged QR. Service ownership and transfer behavior remain
  independent of UI polling.

## 0.1.1 preview.2 — Android background sharing and mobile controls

[Downloads and scope](docs/distribution/preview-0.1.1-2.md): signed ARM64 direct
APK and rebuilt Intel macOS DMG. Both Android channels pass API36 emulator
functional suites with thirty-second background sampling. The final direct
certificate matches FileInfra0.5.16; older preview signing identity is preserved.

- Add a non-exported Android data-sync foreground service, ongoing notification
  Stop, bounded platform lifetime and ownership checks around Rust starts/stops.
- Make active addresses openable and copyable, generate local QR codes without
  keys, and retain the working floating Start/Stop action.
- Replace large mobile language/theme selects with compact settings and styled
  choices; refine grouped surfaces and connection hierarchy.
- Advance only Android build code to 100003. Preserve preview signing identity;
  support an explicit independent direct channel and Linux/macOS builders.
- Add native lifecycle/address tests, browser QR/interaction checks and an
  isolated Android runtime workflow. See [current source scope](docs/distribution/android-background.md).
- Pass 136 browser, 37 native Rust and 60 packaging-tool cases; build and inspect
  both Android ABIs in preview/direct channels. Emulator and physical-device
  results remain separate from these source and package checks.
- Rebuild the current Intel macOS and iOS simulator hosts against the same
  37-file export; iOS passes three native cases and macOS passes relocated-window
  display and native clean exit. Physical devices and signing remain separate.

## 0.1.1 preview.1 — Apple hosts, port fallback and neutral layout

[Preview scope](docs/distribution/preview-0.1.1.md):
[main CI](https://github.com/zocs/inout-next/actions/runs/49863694274) passes six
platform stages; [isolated iOS CI](https://github.com/zocs/inout-next/actions/runs/49889938701)
passes three native cases on iOS 18.6/x86_64. The original arm64 iOS job could
not acquire a runner. Release artifacts match the tested export; signing,
physical devices and store acceptance remain separate.

Advance package version to 0.1.1 and explicit Android/iOS build codes to 100002,
preserving native identity. Android package checks compare the declared version
and build code instead of a fixed historical release. iOS control tests exercise
the default port and read the actual port, avoiding unnecessary keyboard setup.
Native tests explicitly scroll controls into view, confirm permission switches
and isolate network sessions across service restarts. A manual iOS workflow
supports Intel fallback when hosted arm64 runners cannot be acquired, reusing
the accepted export after matching production source and Linux checks.

Local core62/native34/Python57/browser133 checks pass. macOS CLI endurance passes
362 cycles over 5 hours 3 minutes with zero failures; iOS endurance passed69
cases before simulator control/focus failures and has no five-hour pass.

- Explicitly close HTTP/1.x connections on errors with potentially unread request bodies, preventing a rejected upload from leaving a stale pooled connection for the next operation; verify immediate rejection, retained files and fresh-connection health through real TCP tests.
- Default CLI/native startup to 5050; retry only occupied ports across at most 20 consecutive bindings, preserve the actual native port for the next start and keep strict injected-provider startup unchanged.
- Add an iOS private-storage foreground host, explicit static-archive XcodeGen composition, stable bundle/build identity, resource/dependency checks and build/install/native-test automation.
- Verify iOS simulator transfers, keyed management, Home/manual restart and incomplete-upload Stop; verify a relocated Intel macOS window and native clean quit separately from full UI automation/signing.
- Replace the default green surfaces with Radix Slate/Indigo references, retain stored theme identity, group wide-screen access/key settings, prioritize narrow-screen connection state and respect mobile safe areas.
- Add automatic Apple build/test commands that require three passing native cases with no skips or expected failures, and a serial iOS simulator CI stage; remote CI, physical devices, scoped storage, accessibility and store acceptance remain separate gates.

- Add local English, Simplified Chinese and Traditional Chinese catalogs, system-language selection and Slate/Indigo, tangerine, ocean and berry themes with validated product-independent preferences, cached formatting and stable file/transfer state.
- Preserve the publication-check warning after a lost upload response; resolve actual Chinese script/region subtags without confusing private-use tokens; keep browsing usable for unrepresentable timestamps.
- Permit explicitly enabled public uploads and supported management/rename. Keep published-entry deletion independently permissioned and authenticated; update browser action visibility and optional-key native setup.
- Add revision-checked atomic permission/key snapshots and bounded process-local transfer observations. Already-admitted handlers/GET bodies retain admission; no public permission or history-control endpoint is added. Native live settings and browser ownership across authentication transitions remain pending.
- Define Rust native rendering for the final app, retaining Next.js for HTTP browsers and Tauri as a transitional preview. Document egui/Slint/Iced tradeoffs, exploratory paired Linux measurements and the unpassed target/input/accessibility/licensing gates in English and Chinese.
- Synchronize the live-permission upload regression with actual admitted transfer progress, preserving its real paused body and publication/revision checks across desktop platforms.

The earlier 0.1.0 localization/live-policy checkpoint [CI 43744797175 at abeabd1](https://github.com/zocs/inout-next/actions/runs/43744797175) passes all six serial targets. Every desktop target passes 33 native tests; Linux passes 53 tool/131 browser cases, and Android passes seven Kotlin cases and locked arm64 compilation. Five server ZIPs, six desktop packages and the unsigned APK pass architecture/resource inspection against its exact 36-file export. [Platform status](docs/platforms.md) and [package measurements](docs/distribution/size-and-runtime.md) retain this historical checkpoint separately from 0.1.1.
[CI 43744797175 at abeabd1](https://github.com/zocs/inout-next/actions/runs/43744797175) passes all six serial targets for the earlier localization/live-admission source, before host extraction and Slint composition. Every desktop target passes 33 Tauri native tests; Linux passes 53 tool/131 browser cases, and Android passes seven Kotlin cases and locked arm64 compilation. Five server ZIPs, six desktop packages and the unsigned APK pass architecture/resource inspection against the exact 36-file export. [Platform status](docs/platforms.md) and [package measurements](docs/distribution/size-and-runtime.md) record the historical checkpoint and its limits.

Existing desktop preview.1 and Android preview.2 assets remain separate earlier releases. No Rust-rendered application preview or stable release is published by these changes.

## v0.1.0-preview.2 — Android foreground preview

- Add an Android private-storage host sharing files with another device's HTTP browser, using the existing Rust storage, authentication and file-operation modules.
- Expose native storage/folder/manager/foreground capabilities. The mobile UI explains persistence and foreground lifetime, hides unsupported actions and uses larger touch controls.
- Stop sharing on Home/root Back; resume requires manual Start. Serialize pending suspension/start/stop, retain files during Activity recreation and clean up the owned service on final destruction.
- Give the Android shutdown worker sole ownership of final process termination, preventing framework exit from racing active renderer threads after service cleanup; preserve desktop exit behavior.
- Materialize the raw Next export from a bounded SHA-256 index before Rust initialization, keeping runtime resources separate from uploaded files. Preserve underscore-prefixed Next assets through Android packaging.
- Pin API36/min24, NDK28.2.13676358, JDK17, AGP8.13.1, Kotlin2.2.20 and Gradle8.14; retain text scaffolding while excluding generated/binary/private files. Build one ABI with verified locked Cargo children.
- Add APK manifest/resource/ABI/ELF/native ZIP/signature inspection, actual Kotlin assets tests and release-APK HTTP/browser/lifecycle verification on an API36 x86_64 emulator with4 KiB pages.
- Use the separate `.preview` package identity and preview certificate; production/FileInfra/store signing remains independent. Add Android arm64 packaging to the single serial CI queue.

[Preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.2) delivers the signed arm64 APK (16,135,122bytes / 15.39MiB), a bilingual guide and checksums, with package version0.1.0/code100001. [CI 43704226914](https://github.com/zocs/inout-next/actions/runs/43704226914) passes all six serial targets at4dd4b51, including 32 native tests per desktop target, 53 tool/91 browser/seven Kotlin tests and exact Android package/resource/alignment inspection. The [Android guide](docs/distribution/android-preview.md) records usage and validation limits. Physical arm64/16 KiB/two-device Wi-Fi, SAF, native foreground Service, local import/manager, AAB/store acceptance and iOS remain later milestones.

## 0.1.0 — Desktop preview (v0.1.0-preview.1)

- Add an independent Rust file service and CLI, static Next.js manager and Tauri desktop host.
- Separate product branding, stable installation identity, storage providers and compiled feature modules.
- Display the app as **inout**, preserving the `inout-next` repository/slug and stable installation identity; add a reusable dot-matrix wordmark and lightweight readiness-driven startup.
- Support read-only or keyed sharing, bearer/HttpOnly sessions, streamed upload/download, ranges and capability-aware file management.
- Use a measured 128 KiB default download buffer with validated 16–128 KiB host tuning, and position filesystem ranges on the original opened handle.
- Add hidden, keyboard-accessible native diagnostics: temporary buffer controls, bounded read-only loopback tests, cancellation and reset on close/Stop, with no HTTP control route or telemetry.
- Guard diagnostic replies/errors/finalizers across Stop/restart so obsolete actions cannot replace results or unlock newer work.
- Use current file-handle metadata in the Windows protected-upload alias regression so an open writer's cached directory size does not prevent the safety check.
- Separate macOS compilation from bundling and permit at most three total bundle attempts for DMG creation's transient resource-busy error, with retained logs and no recompilation; other packaging errors remain fatal.
- Derive startup removal from actual CSS transition timing with a one-second ceiling and immediate reduced-motion cleanup, preserving usable controls throughout the exit.
- Enforce root containment, portable path validation, collision-safe publication, immutable public resources and bounded shutdown.
- Add native folder selection, effective sharing settings, an isolated manager and shutdown independent of pending dialogs.
- Improve mobile layout, keyboard focus, navigation/error states, transfer progress/cancellation and accessibility.
- Provide CLI ZIPs and native Linux/Windows/macOS packages with serial target CI and resource/identity checks.
- Verify the buffer/startup/diagnostic checkpoint on all five serial desktop targets and inspect its five CLI ZIPs/six native packages against the tested 35-resource export.
- Document architecture, API contracts, design tokens, platform limits, signing reuse, early store/privacy requirements and measured core transfer/size costs.
- Define future default-address and QR requirements around explicit user choice, confirmed hotspots, recent network changes, stable recommendations and simple connection labels; these features are not implemented yet.

[The desktop prerelease](docs/distribution/preview.md) provides the verified five-target packages and checksums for testing. Its packages remain separate from the later Android foreground composition above. SAF/native foreground Service, iOS, the new port-fallback and QR recommendation changes, durable resume, directory copy, Windows move/rename, older Linux compatibility, offline GUI packaging and installed/store validation remain future work. No stable release is published yet.
