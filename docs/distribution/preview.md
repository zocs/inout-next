# Desktop preview

This guide preserves the 0.1.0-preview.1 packages. Current
[preview.4](preview-0.1.1-4.md) supplies updated macOS packages;
[Apple source builds](apple-preview.md) add iOS simulator/device compilation,
neutral layout and default port 5050 with consecutive-port fallback. For the
older macOS download, select port 5050 explicitly to avoid the common port 5000
system-service conflict; that download does not include automatic fallback.

[Download v0.1.0-preview.1](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.1). This is a prerelease for testing, with package version 0.1.0. The five desktop targets were built and tested at [c004d68](https://github.com/zocs/inout-next/actions/runs/43649949553); the preview tag adds product documentation without changing the application. [Android v0.1.0-preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.2) has a separate arm64 APK and [foreground-sharing scope](android-preview.md). No iOS artifact is included in this release; the current Apple source guide records the separate unreleased work.
Current Slint source keeps compact permission-preset focus borders inside their rows, preserving desktop density and complete pointer/keyboard focus feedback. The latest local source tests and compilation are recorded in [native verification](../native-gui.md#functional-slint-desktop-trial); they do not replace the released previews or establish installed/device/signing readiness.

[Download v0.1.0-preview.1](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.1). This is a prerelease for testing, with package version 0.1.0. The five desktop targets were built and tested at [c004d68](https://github.com/zocs/inout-next/actions/runs/43649949553); the preview tag adds product documentation without changing the application. [Android v0.1.0-preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.2) has a separate arm64 APK and [foreground-sharing scope](android-preview.md). iOS remains scheduled for later adaptation and device validation.

These released GUI packages use the transitional Tauri host. The current source also has a separate [Slint native desktop trial](../../apps/native-slint/README.md), with no embedded WebView. Its release executable embeds the validated static browser export; `native-slint-trial.zip` contains that executable, product metadata, usage documents and source/framework notices, without a duplicate `web/` directory. These packages are separate from the server ZIPs and published installers below. Slint is evaluated first, with egui as the fallback. This source trial does not replace preview.1/preview.2 or establish installed/offline, mobile, signing or store acceptance.

Current Slint source uses compact desktop controls, grouped folder/permission setup and one Start/Stop action after the inputs and selected preset consequence. Common folders sits beside the Folder label above the path/chooser row; the password placeholder states that it may be left blank. Advanced details follow the action. Numbered connection guidance, a real QR/address, Copy/Open in one row and compact actual permissions retain English/Simplified/Traditional Chinese labels. Standard setup and address controls fit the tested initial desktop viewports without manual scrolling; expanded details and diagnostics may scroll. Independent Upload/Manage/Rename/Delete and live Apply retain the listener/key/admitted requests; receiving browsers reload for updated actions. Five name-button activations within five seconds open inline temporary buffer controls and one bounded read-only same-device test. Diagnostic drafts/results are not saved. About contains standard product/licence information. [Native verification](../native-gui.md#functional-slint-desktop-trial) and [usage](../../apps/native-slint/README.md) record current source scope separately from the released previews and older trial archives below. No replacement preview package or installed/device validation is implied.

Current source also negotiates public-resource gzip and content ETag/304. Newly produced CLI/Slint ZIPs include the common codec notices, and generated Tauri resources retain the same document. [Local delivery checks](size-and-runtime.md#local-public-resource-delivery) have separate source/binary scope; the preview.1 downloads and historical CI packages described here keep their original behavior and layouts.

Current filesystem source offloads listing/upload disk work and joins pending jobs on cancellation. [Local storage checks](size-and-runtime.md#local-storage-io) use a newly built API-only CLI, including Stop during held writes/fsync; no replacement preview archive is produced by that verification. Kernel calls can delay cleanup, and released/native/Android packages retain their earlier source and runtime scope.

[Historical CI 44239092778 at d42048d](https://github.com/zocs/inout-next/actions/runs/44239092778) provides inspected Slint trial ZIPs for all five desktop targets after passing locked tests, strict Clippy and optimized builds. Those older ZIPs carry the exact `web/` export beside the executable and precede the current embedded-export composition. They include the Windows software-fallback and language/theme value-write fixes; both exact Windows packaged programs pass startup/choices/theme retention and normal close without starting sharing. [Local Windows source validation](../native-gui.md#windows-default-renderer-and-input) separately covers CJK-root files and original-upload continuity. Download that earlier trial from the run's platform artifact using the native guide; [its measurements](size-and-runtime.md#windows-fallback-and-input-ci-packages) retain the same package scope. The release links and installation instructions below still describe preview.1's Tauri packages. Trial artifacts have not replaced that release.

Current browser source adds TOP for long scrolled file pages and separates left-rail file-location/permission advice into paragraphs. Returning upward preserves forms and transfers with reduced-motion and modal-focus guards. This changes no published preview package.

Current browser source uses Vite + React, preserving the static `out/index.html`, `_next/` resource layout and prerendered startup. The export includes a separate native-host chunk loaded only at existing trusted native/development origins; packaging must retain every exported resource. [Local browser-build measurements](size-and-runtime.md#local-vite-browser-build) are separate from the Next-built preview downloads and historical CI artifacts; this migration produces no replacement native package, target-runtime, installed/offline or signing acceptance.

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
