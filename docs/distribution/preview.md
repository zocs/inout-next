# Historical desktop preview 0.1.0-preview.1

This guide preserves the original Tauri desktop packages and verification scope. For current native downloads, use [alpha.1](0.1.2-alpha.1.md); it includes the expanded platform set and explicit Android/iOS signing instructions. Older packages keep their original behavior and dependencies.

[Download v0.1.0-preview.1](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.1). Package version is0.1.0. Five desktop targets were built and tested in [CI43649949553](https://github.com/zocs/inout-next/actions/runs/43649949553); the tag adds documentation without changing application bytes. This release has no Android or iOS application package. [Android0.1.0-preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.2) is a separate historical release.

These downloads precede automatic port fallback. For older macOS downloads, explicitly select an available port such as5050 to avoid the common5000 system-service conflict. Current service defaults and network behavior are described in the [README](../../README.md) and [network guide](../network-selection.md).

## Choose a GUI package

| System | Release asset | Runtime requirement |
| --- | --- | --- |
| Windows x64 | `inout-next-0.1.0-windows-x64-setup.exe` | WebView2; the installer can download its bootstrapper |
| Windows x86 | `inout-next-0.1.0-windows-x86-setup.exe` | x86 WebView2; 32-bit Windows OS operation remains unverified |
| Linux x64 | `inout-next-0.1.0-linux-x64.AppImage` | Modern Linux; built on Ubuntu 22.04, with a bundled webview library closure |
| Linux x64 | `inout-next-0.1.0-linux-x64.deb` | Declared system WebKitGTK 4.1/GTK3 dependencies |
| macOS Apple Silicon | `inout-next-0.1.0-macos-arm64.dmg` | Apple system webview; signing/notarization/device installation remain unverified |
| macOS Intel | `inout-next-0.1.0-macos-x64.dmg` | Apple system webview; signing/notarization/device installation remain unverified |

The application displays **inout**; stable OS installation and disk-image labels remain **Inout Next**. These packages contain a Tauri GUI. Files named `inout-next-0.1.0-<target>-server.zip` contain the separate CLI service and static web manager, rather than a portable desktop GUI.

Choose a folder in the desktop window. Enable local-network sharing to connect from another device, then use a displayed LAN address. Uploads and management require an access key; generate or enter one before enabling writes. Closing the manager stops sharing, and quitting the main window performs controlled shutdown.

## CLI and checksums

CLI ZIPs cover Linux x64, Windows x86/x64 and macOS ARM64/Intel. Extract the whole ZIP so `web/` remains beside the server, then follow its `QUICKSTART.txt`. Running the compiled service needs no Node or Python. The default listener is `127.0.0.1:5000`; select a LAN listener explicitly when sharing with another device.

`SHA256SUMS.txt` covers all released packages and `PREVIEW-README.txt`. Compute the downloaded file's digest with `sha256sum <filename>` on Linux, `shasum -a 256 <filename>` on macOS or `Get-FileHash <filename> -Algorithm SHA256` on Windows, then compare its corresponding manifest entry.

## Scope of this preview

All five target CI jobs, strict Clippy, browser file operations and the complete package resource/architecture inspection pass. Windows has earlier bounded native picker/manager/file/shutdown checks. Package extraction and runner execution remain separate from installation, offline operation, physical-device validation and signing/store acceptance.

This desktop preview does not include the new automatic port-fallback change, network-recommendation/QR flow or later Android composition. Android's app-private foreground APK is described in its separate guide; SAF, native foreground Service, local import/manager and iOS remain incomplete. Durable resume, directory copy, Windows move/rename, Ubuntu 18.04 and offline Windows GUI portability are separate milestones. See [platform readiness](../platforms.md) and [network planning](../network-selection.md).

For testing feedback, include the release asset, operating system, chosen sharing mode and the steps that caused the problem. Avoid publishing access keys or private filenames.
