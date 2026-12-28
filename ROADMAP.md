# Roadmap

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

Network events, confirmed hotspots and successful-use feedback; real two-device scanning and target frame/energy measurement; durable resume/retry/crash recovery; native history/safe-open; SAF/scoped/alternate providers; archives, editor and search as registered modules.

## Technology direction

Retain Rust storage/HTTP/host contracts and static Vite + React pages with the existing exported resource layout. Slint is evaluated first, with egui as the fallback; Tauri remains the transitional delivery host.

## Native adoption and stores

Evaluate Slint first, egui as fallback. Complete platform, Chinese input, keyboard/accessibility, licensing/distribution and measured frame/idle/energy gates before replacing Tauri. Target compilation is not device acceptance. See [native evaluation](docs/native-gui.md).

Complete [store gates](docs/distribution/store-readiness.md), [privacy](docs/distribution/privacy-data-inventory.md), reproducible builds, signing/upgrade checks and device/reviewer flows. Direct packages and store candidates stay distinct; Mac App Store needs a separate sandboxed/signed profile.
