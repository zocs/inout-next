# inout

The minimum platform scope is Android, Windows, Linux and macOS. The egui trial now includes separate macOS Intel/Apple Silicon application ZIPs, without WebView2. Android currently remains the Tauri ARM64 preview; egui Android integration is an open adoption gate, not supplied by desktop compilation.

[Preview.3](docs/distribution/0.1.2-preview.3.md) adds an opt-in egui/eframe Fluent desktop comparison for Windows x86/x64 and modern Linux x64. It reuses the same Rust service, embeds pages without a browser engine and keeps a focused English/session-only workflow. Slint remains the first evaluation; neither trial is adopted as the production renderer.

[0.1.2 preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.2-preview.2) adds small Slint native trial packages: Windows x86/x64 ZIPs (7.47/7.57 MiB), without WebView2, and a separate Ubuntu 18.04/glibc 2.27 AppImage (10.33 MiB). These use an alternate evaluation interface; they do not yet have the Tauri Home/Settings, tray, tools setup or selected-file workflow. The modern Tauri AppImage and other platform packages remain in preview.1. Tauri Windows portable still requires installed WebView2; no hundreds-of-megabytes browser runtime bundle is published. See [compatibility and framework scope](docs/distribution/0.1.2-preview.2.md).

Choose desktop packages for a graphical app: Windows *-portable.zip, Linux
.AppImage/.deb, or macOS .dmg. Packages ending in *-cli.zip are command-line
editions without a desktop window, intended for headless or scripted use. Desktop
apps already include the service and need no separate CLI download. The CLI
executable remains share-server.

[The0.1.2 preview](https://github.com/zocs/inout-next/releases/tag/v0.1.2-preview.1) adds Home/Settings navigation, system Downloads on first launch, common-folder shortcuts, desktop selection of individual files, independent address QR buttons and service activity. Selected files form a read-only namespace; sibling files stay private. Desktop Settings controls closing to the tray, with localized status, Stop and Quit. Optional tools share text through the dedicated authorized tools listener and generate QR codes locally. The default upload ceiling is now 1 TiB; --max-upload-bytes remains configurable. A real 3 GiB upload, disk hash, download hash and suffix range passed; 70+ GiB endurance is not yet established. See [the preview guide](docs/distribution/0.1.2-preview.md).

inout shares a folder with another device through a browser. It combines an independent Rust service, a static Vite + React manager and Tauri desktop/mobile hosts. The first regular release is [0.1.1](docs/distribution/0.1.1.md), available from [GitHub Releases](https://github.com/zocs/inout-next/releases/tag/v0.1.1). Check the release guide for package, runtime and signing scope.

Start sharing and scan the primary QR or open its URL on a device on the same network. Folded network addresses, primary switching and QR enlargement do not restart the service. Native hosts remember the folder but require explicit Start after recreation. Stop closes the listener and cancels incomplete work.

The browser supports browsing, downloads, streamed uploads, capability-aware management and bounded text/image/media previews. Uploads and management are opt-in; deletion requires an access key. It includes English, Simplified Chinese, Traditional Chinese, four themes and keyboard-accessible recovery/return-to-top. Frosted surfaces have opaque contrast/transparency fallbacks.

## Run

Build using Rust 1.99.1, Node 26.13.1 and Python 3.14. Delivered binaries and pages need neither Node nor Python.

    npm ci --prefix apps/web
    npm run build --prefix apps/web
    cargo run -p share-cli --locked -- --root /path/to/shared-folder --web-dir apps/web/out --listen 127.0.0.1:7100

Open http://127.0.0.1:7100. The folder must exist and be separate from exported web resources. Default access is read-only; Ctrl-C stops. Bind to 0.0.0.0 to share on a trusted LAN. Native/CLI startup prefers 7100 and retries at most 20 consecutive ports only when one is occupied.

    python3 scripts/create_key.py ./access.key
    cargo run -p share-cli --locked -- --root /path/to/shared-folder --web-dir apps/web/out --listen 0.0.0.0:7100 --writable --key-file ./access.key

Keep the key outside the share and enter it in the receiving browser. HTTP authentication controls access without encrypting credentials or files. Selecting only the files module removes upload/manage routes. Run share-server --help for limits. Invalid listings or mutation receipts expose recovery; refresh the destination before retrying uncertain operations.

## Native apps

Run npm ci --prefix apps/desktop, then npm run tauri --prefix apps/desktop -- dev. Desktop selects a folder, defaults to LAN sharing and offers an isolated local manager. The picker opens at the previous selection; the actual bound port is retained for the next start. Unix startup no longer walks unrelated shared files.

Android first selects an existing system Downloads folder when available, with private storage as a fallback. External selection initiates version-aware file access authorization and Start rechecks the grant. An owned foreground service retains sharing across Home and provides notification Stop. Minimum API 24 is declared; older WebViews, Android 10 external access and physical-device behavior need separate checks.

iOS shares private storage in the foreground. Leaving the foreground stops sharing; return requires manual Start. Unsigned ARM64 compilation and simulator tests do not establish physical installation or signing.

The [opt-in Slint trial](apps/native-slint/README.md) uses renderer-free share-host and embedded pages, with independent live permissions, native themes, diagnostics and key clipboard protection. It does not replace release Tauri hosts. See [native evaluation](docs/native-gui.md) and [notices](apps/native-slint/THIRD_PARTY.md).

## Verify

    npm run typecheck --prefix apps/web
    npm run test:build --prefix apps/web
    npm run build --prefix apps/web
    cargo test --workspace --locked
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
    cargo test --manifest-path apps/native-slint/Cargo.toml --locked
    python3 -m unittest discover -s tests
    npm run test:e2e --prefix apps/web

Browser tests use real Rust HTTP; native-host browser fixtures explicitly simulate Tauri IPC. [Platforms](docs/platforms.md) and [release guidance](docs/distribution/0.1.1.md) separate compilation, runtime, installation/upgrades, signing and device acceptance.

Storage owns containment, safe publication and cancellation. HTTP enforces authorization and limits. Public resources use bounded snapshots, compression and validators; upload ancestor reservations survive cancellation until provider work completes. Branding comes from product.json; config/native-identity.json holds stable installation/resource/upgrade identity. Display changes preserve identity and signing channels.

- [中文说明](README_zh.md) · [Documentation](docs/README.md)
- [Requirements](docs/requirements.md) · [Roadmap](ROADMAP.md) · [Architecture](docs/architecture.md)
- [API](contracts/api-v1.md) · [Modules](docs/modules.md) · [Branding](docs/branding.md) · [Design](DESIGN.md)
- [Addresses](docs/network-selection.md) · [Signing](docs/distribution/signing.md) · [Privacy](docs/distribution/privacy-data-inventory.md) · [Stores](docs/distribution/store-readiness.md)

Historical previews retain their artifacts. Regular release status does not establish store acceptance, physical-device clearance or compatibility with every historical OS.
