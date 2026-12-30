# Roadmap

Android, Windows, Linux and macOS are the minimum support scope. Framework adoption requires a usable application and platform adapters on all four, not merely toolkit target support. egui desktop trials now include macOS x64/arm64; Android native activity, storage grants, input, lifecycle and ARM64 packaging remain required work.

The egui/eframe core desktop comparison is now implemented as an opt-in trial. Next compare actual Windows input/graphics/accessibility, coherent platform typography, persisted settings and feature coverage against Slint under matched conditions. Do not infer a winner from package size, screenshots or cross-compilation alone.

## Native framework comparison

Slint remains the first evaluation, now with lightweight Windows x86/x64 and Ubuntu 18.04 AppImage trials. egui/eframe is an active comparison candidate for Fluent desktop presentation, rather than waiting for Slint to fail. Compare the same directory selection, Start/Stop, address/QR and permission workflow using the same host/storage contracts; measure package size, offline dependencies, input/accessibility, renderer compatibility and feature coverage before adoption. Mobile Slint feedback is encouraging but does not replace grant/lifecycle/input/device acceptance. Do not ship a full browser engine as the default portable solution.

## 0.1.2 preview

The current source completes the native Home/Settings hierarchy, system Downloads/shortcuts, read-only selected-file sharing, per-address QR, bounded host activity, optional shared-text/QR tools and desktop tray controls. Android adds actual-address notification updates and a Quick Settings tile for Stop or restart using the last confirmed in-process configuration. Cold tile activation opens setup; access keys are not saved.

Prioritize real two-device 70+ GiB endurance, locked-down Windows portable execution, Linux AppImage GUI on representative distributions, and physical Android notification/tile/grant/background behavior. The 3 GiB integrity probe establishes transfer behavior beyond the old default limit, not those target gates. Renderer adoption remains a separate decision; retain Slint-first evaluation with egui/eframe as an active comparison; iced is an additional candidate.

[0.1.1](docs/distribution/0.1.1.md) is the first regular Rust service/static manager/Tauri release. Historical previews retain their scope. Slint stays opt-in.

## Implemented

- Independent domain, storage, HTTP and CLI; renderer-free host/session/diagnostics.
- Static Vite + React manager with authentication, management, streaming, bounded previews and keyboard recovery.
- Compressed resource snapshots/validators, safe publication and cancellation-owned upload ancestors.
- Directory memory, LAN/QR, consecutive-port fallback, Android external grants/background ownership and foreground iOS.
- Localized frosted themes, explicit primary selection and reduced-motion startup.
- Optional Slint live permissions, embedded pages and protected key clipboard.

## Maintenance priorities

- Full macOS/Windows GUI, installer/uninstaller/upgrade, offline WebView2 and real 32-bit Windows.
- Android minimum/current OS, Android 10 external storage, denial/revocation, physical ARM64/16 KiB, Wi-Fi, background/battery and signing continuity.
- Apple Silicon execution, signed physical iOS/iPadOS, minimum OS, IPv6/local-network, VoiceOver and scoped documents.
- Ubuntu 18.04/glibc 2.27 CLI compatibility plus an explicit WebKitGTK GUI strategy; Linux ARM64 packaging.
- Clean-source builds and resource consistency independent of caches.

## Next capabilities

Network events, confirmed hotspots and successful-use feedback; real two-device scanning and target frame/energy measurement; durable resume/retry/crash recovery; durable native history/safe-open; SAF/scoped/alternate providers; archives, editor and search as registered modules.

## Technology direction

Retain Rust storage/HTTP/host contracts and static Vite + React pages with the existing exported resource layout. Slint is evaluated first, with egui/eframe as an active comparison; Tauri remains the transitional delivery host.

## Native adoption and stores

Evaluate Slint first and actively compare egui/eframe. Complete platform, Chinese input, keyboard/accessibility, licensing/distribution and measured frame/idle/energy gates before replacing Tauri. Target compilation is not device acceptance. See [native evaluation](docs/native-gui.md).

Complete [store gates](docs/distribution/store-readiness.md), [privacy](docs/distribution/privacy-data-inventory.md), reproducible builds, signing/upgrade checks and device/reviewer flows. Direct packages and store candidates stay distinct; Mac App Store needs a separate sandboxed/signed profile.
