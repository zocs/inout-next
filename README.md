# inout

**Share a folder. Connect in a browser. Transfer files.**

[Download](https://github.com/zocs/inout-next/releases/latest) · [中文](README_zh.md) · [Release history](docs/releases.md) · [Roadmap](ROADMAP.md)

Run inout on one device and open its address on another. Files stay on your local network; receiving devices need only a browser. The project uses an independent Rust service and a static React manager, with no dufs dependency or cloud relay.

## Download

**Stable: [0.1.1](https://github.com/zocs/inout-next/releases/tag/v0.1.1).** It uses the transitional Tauri client. Native development focuses on egui; Slint is a historical comparison.

| Platform | Stable 0.1.1 package | Requirements |
| --- | --- | --- |
| Windows x64 | Installer EXE | Installed WebView2 |
| Android ARM64 | APK | Development signature; physical-device acceptance remains limited |
| Linux x64 | AppImage / DEB | System graphics and desktop libraries |
| macOS Intel | DMG | Unsigned, not notarized |
| Apple Silicon / iOS | No installable stable package | [Apple platform status](docs/distribution/apple-preview.md) |

[Choose an asset and verify its checksum](https://github.com/zocs/inout-next/releases/tag/v0.1.1). Desktop apps contain the service. Archives ending in server.zip or cli.zip have no application window. Unsigned iOS archives are development artifacts, not installable iPhone packages.

**Native preview: [0.1.2-alpha.1](https://github.com/zocs/inout-next/releases/tag/v0.1.2-alpha.1).** It provides egui desktop/Android packages and the transitional iOS unsigned IPA for self-signing. Windows Common Controls activation is fixed; OpenGL 2.0+ remains required. See [release history](docs/releases.md) for package and runtime limits.

Alpha.1's Android APK now uses FileInfra's certificate. Earlier Debug-signed installations require backup and uninstall before installation; see [signing and installation limits](docs/distribution/0.1.2-alpha.1.md#known-limits).

## Quick start

1. Install or extract the application for your device.
2. Choose a folder or supported file selection.
3. Set permissions and an optional access key, then start sharing.
4. Open the displayed address or scan its QR code on another device.
5. Stop sharing when finished; Stop interrupts unfinished transfers.

Use the same network or your own VPN. Files normally use **7100** and optional tools **7200**. If a port is occupied, use the actual displayed address and allow it through the firewall.

## Features

- Browse, download and stream uploads through a browser.
- Control upload, management, rename and delete permissions independently.
- Publish uploads after staging completes; enforce containment and authorization on the server.
- Share bounded text and generate QR codes with the optional tools module.
- Preview common text, images, audio/video and PDF within supported limits.
- Native previews add file selection, per-address QR, activity and tray/notification controls.

Default upload ceiling: **1 TiB**, configurable in CLI. Filesystem limits and free space apply. A 3 GiB integrity/range probe passed; 70+ GiB endurance and durable resume remain unverified. Office/archive/HEIC previews are unavailable.

## Compatibility

| Platform | Current limits |
| --- | --- |
| Windows | Tauri needs WebView2; egui needs OpenGL 2.0+. The historical preview.6 loader defect is fixed in alpha.1. |
| Linux | Native ubuntu18 AppImages require GLIBC 2.27; modern packages require 2.39. Try --appimage-extract-and-run if FUSE is unavailable. |
| macOS | Select Intel or Apple Silicon. Native previews are unsigned/not notarized; Apple Silicon execution and older systems remain unverified. |
| Android | Native ARM64 packages ran in an API 36 emulator with ARM64 translation; physical devices, old Android and power behavior remain separate. |
| iOS | Transitional foreground/private-storage host; no unsigned IPA distribution with self-signing instructions or egui adapter. |

HTTP access keys authorize requests; they do not encrypt files or credentials. Use a trusted LAN or VPN. [Platform details](docs/platforms.md) distinguish compilation, runtime, installation and signing.

## Development

Development egui now places desktop Start/Stop beside selection, labels folder shortcuts and adds brief QR/page transitions with Reduce motion. The runtime icon uses rounded desktop corners. These refinements are included in alpha.1.

Use Rust **1.99.1**, Node **26.13.1** and Python **3.14**. Released apps do not need Node or Python.

    npm ci --prefix apps/web
    npm run build --prefix apps/web
    cargo run -p share-cli --locked -- --root /path/to/folder --web-dir apps/web/out

The folder must exist. CLI defaults to read-only and loopback; add --listen 0.0.0.0:7100 for LAN access. Use preview/egui-app for native development or preview/slint-app for the retained comparison, with separate CARGO_TARGET_DIR values.

    cargo test --workspace --locked
    python3.14 -m unittest discover -s tests
    npm run typecheck --prefix apps/web
    npm run test:e2e --prefix apps/web

**CI note:** validate locally first, accumulate coherent commits before pushing and use limited Actions for target gaps. The full package workflow is manual; a green build is not device/signing acceptance. Before iOS simulator use, check local and host RAM, pressure, swap and workloads, then serialize work or defer.

Future releases use alpha, beta, rc, then stable labels and require Android, Windows x86/x64, Linux AppImage, macOS Intel/Apple Silicon and iOS ARM64 unsigned IPA with self-signing instructions. Existing tags retain their scope. See [release policy](docs/distribution/release-policy.md).

[Documentation](docs/README.md) · [Architecture](docs/architecture.md) · [API](contracts/api-v1.md) · [Design](DESIGN.md) · [Changelog](CHANGELOG.md)

## License

[MIT](LICENSE) © zocs. Dependencies retain their licenses; keep the [third-party notices](THIRD_PARTY.md).
