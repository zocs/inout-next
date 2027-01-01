# inout

[简体中文](README_zh.md)

inout shares files between devices on a local network. Select a folder, start sharing, then open its address or scan its QR code on another device. Receiving devices use a browser.

The project combines an independent Rust service, a static React manager and native clients. It has no dufs dependency. Tauri is the transitional desktop/Android client. Current native UI work prioritizes egui with Apple Human Interface Guidelines; Slint preview.4 remains a comparison.

## Download

[GitHub Releases](https://github.com/zocs/inout-next/releases)

| Edition | Packages | Guide |
| --- | --- | --- |
| Tauri preview | Android ARM64 APK; Windows x86/x64 portable ZIP; Linux x64 AppImage/DEB; macOS x64/ARM64 DMG | [preview.1](docs/distribution/0.1.2-preview.md) |
| Slint preview.4 | Android ARM64; Windows x86/x64 portable; modern/Ubuntu 18.04 Linux AppImage; macOS x64/ARM64 | [preview.4](docs/distribution/0.1.2-preview.4.md) |
| egui preview.6 | Android ARM64; Windows x86/x64 portable; modern/Ubuntu 18.04 Linux AppImage; macOS x64/ARM64 | [preview.6](docs/distribution/0.1.2-preview.6.md) |
| CLI | Windows, Linux and macOS archives ending in -cli.zip | [preview.1](docs/distribution/0.1.2-preview.md) |

The latest stable version is [0.1.1](https://github.com/zocs/inout-next/releases/tag/v0.1.1). Desktop applications include the service and need no extra CLI package. CLI archives have no desktop window; their executable is share-server.

**Release policy:** every new release, including previews, must contain Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS application packages in that release. A missing platform blocks publication. Historical partial framework trials do not satisfy this rule.

**Windows egui preview.6:** the published x86/x64 packages fail to load TaskDialogIndirect on Windows 10 22H2 because their Common Controls v6 manifest is missing. The development fix has been rebuilt and checked in a Windows VM; it is not yet released. Working OpenGL 2.0+ remains required.

## Quick start

1. Install the Android APK or extract/open your desktop application.
2. Select a shared folder. Supported clients prefer system Downloads on first launch.
3. Choose permissions and an optional access key, then start sharing.
4. On another device on the same network, scan the QR or open the displayed address.
5. Stop sharing when finished. Stopping interrupts unfinished transfers.

Files prefer port **7100**; optional tools prefer **7200**. Occupied ports may trigger bounded fallback. Use the actual displayed address and allow its port through the firewall.

On the current development branch, egui enables the tools page by default and remembers an explicit disabled choice. Copy, browser and QR actions sit to the right of each address with hover help. The browser manager keeps Shared folder and Tools in the same navigation rail; on phones these entries appear above the page. These refinements are not included in preview.6.

## Features

- Browse/download and stream uploads through a permission-aware browser manager.
- Publish uploads only after staging completes successfully.
- Independently enable upload, management, rename and delete; deletion requires configured-key authentication.
- Choose a preferred network address and open address-specific QR codes.
- Preview common text, image, audio/video and PDF files within supported limits.
- egui: desktop sidebar, mobile Share/Activity/Settings tabs, fixed Start/Stop, icon actions, native status controls and optional shared-text/QR tools. Closing offers background or stop-and-quit and can remember the choice.
- Tauri preview: Home/Settings, selected-file sharing, host activity, tray and optional shared-text/QR tools.
- Native trials: widgets without a bundled browser engine; feature coverage differs from Tauri.

The default upload ceiling is **1 TiB**, configurable in CLI. Disk space and filesystem limits apply. A 3 GiB integrity/range test passed; 70+ GiB endurance and durable resume are not established.

## Compatibility

| Platform or edition | Requirements and limitations |
| --- | --- |
| Windows Tauri | Requires installed WebView2; no full offline browser-engine bundle. |
| Windows native trials | No WebView2; exact released-package Windows execution is unverified. |
| Modern Linux | Current Tauri/egui builds reference GLIBC 2.39. |
| Ubuntu 18.04 | Both native previews provide a GLIBC 2.27 AppImage; extraction-mode transfers passed in matching containers. |
| macOS | Both Intel native clients passed sharing, background retention and tray controls; unsigned/not notarized, older macOS and ARM64 execution remain unverified. |
| Android | Slint/egui ARM64 development-signed APKs ran in an API 36 emulator with ARM64 translation; physical devices, older Android and power behavior remain separate. |

HTTP keys control access without encrypting files or credentials. Use a trusted network. Office/archive/HEIC preview is unavailable; other formats depend on browser codecs. See [platforms](docs/platforms.md).

## Build from source

Use Rust **1.99.1**, Node **26.13.1**, Python **3.14**. Released programs need neither Node nor Python.

    npm ci --prefix apps/web
    npm run build --prefix apps/web
    cargo run -p share-cli --locked -- --root /path/to/shared-folder --web-dir apps/web/out --listen 127.0.0.1:7100

The folder must exist and stay separate from directory-backed public resources. Bind to 0.0.0.0:7100 for LAN access. CLI defaults to read-only; share-server --help lists configuration.

Check out preview/slint-app for Slint or preview/egui-app for egui. Use a separate CARGO_TARGET_DIR for each branch.

| Client | Build after exporting the web manager |
| --- | --- |
| Tauri | npm ci --prefix apps/desktop, then npm run tauri --prefix apps/desktop -- build |
| Slint | cargo build --manifest-path apps/native-slint/Cargo.toml --release --locked |
| egui | cargo build --manifest-path apps/native-egui/Cargo.toml --release --locked |

Use sequential, resource-limited Docker builds where supported. macOS SDK builds use Mac/Xcode when no Docker cross-toolchain is available. Keep at most two project build-cache versions.

## Development

Initial validation runs locally. Accumulate coherent batches of commits before pushing; reserve limited GitHub Actions for target gaps. Before iOS simulator use, check memory pressure, RAM, swap and existing workloads on both local Mac and build host, then serialize work or defer. iOS device signing/distribution and the egui adapter remain unavailable; simulator/unsigned archives do not satisfy the new release gate.

    cargo test --workspace --locked
    python3 -m unittest discover -s tests
    npm run typecheck --prefix apps/web
    npm run test:e2e --prefix apps/web

Browser tests use the Rust HTTP service; native IPC fixtures simulate their boundary. Compilation, execution, installation and signing are separate checks.

## Documentation

- [Index](docs/README.md) · [Requirements](docs/requirements.md) · [Roadmap](ROADMAP.md)
- [Architecture](docs/architecture.md) · [API](contracts/api-v1.md) · [Modules](docs/modules.md)
- [Design](DESIGN.md) · [Framework evaluation](docs/native-gui.md) · [Changelog](CHANGELOG.md)
- [Signing](docs/distribution/signing.md) · [Privacy](docs/distribution/privacy-data-inventory.md)

## License

Application source is [MIT](LICENSE). Dependencies retain their licenses; keep [third-party notices](THIRD_PARTY.md) and the notices supplied with each edition.
