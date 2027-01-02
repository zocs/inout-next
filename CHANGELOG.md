# Changelog

## Unreleased

- Align product, platform, framework and distribution documentation with alpha.1; preserve historical package scope and clarify signing/device limits.

- Cache Windows egui dependencies and compilation; disable CI debug symbols and incremental state while retaining tests, strict Clippy and PE inspection.
- Use GitHub tag archives for application source; retain required AppImage runtime source and attachment checksums.

## 0.1.2-alpha.1

- Re-sign the Android attachment with FileInfra's verified certificate; retain package/version and application content, update checksums and document migration from the earlier Debug signature.
- Move desktop sharing actions beside selection, improve quick folders and add Fluent switches, brief transitions and About attribution.
- Fix Windows Common Controls activation and resource compilation paths.
- Preserve browser tools drafts and provide retry for failed native preference writes.
- Add unsigned ARM64 iOS IPA distribution with self-signing instructions; use embedded resources for foreground/private-storage sharing.
- Package Android, Windows x86/x64, Linux AppImages, Intel/Apple Silicon macOS and iOS. [Verification and limits](docs/distribution/0.1.2-alpha.1.md).

## 0.1.2 preview.6 — egui Apple-oriented interface

- Replace the stacked layout with a desktop sidebar/toolbar, mobile Share/Activity/Settings tabs and grouped views.
- Pin Start/Stop outside scrolling content; move transfer/access records to Activity and settings to labelled grouped rows.
- Use accessible browser/clipboard/QR icons and modal QR/key/path editing with keyboard focus.
- Replace the background toolbar button with close-time Ask/Background/Exit choices and optional persistence, following FileInfra’s operation flow.
- Keep Android Back/gesture from ending the native event loop and leaving a black unresponsive Activity; verify repeated background/reopen.
- Validate layout/input, modal guards, link actions, remembered close choices and text contrast; keep four-platform packages and target limits explicit. [Details](docs/distribution/0.1.2-preview.6.md).

## 0.1.2 preview.5 — egui native application

- Add ARM64 Android GameActivity, native input/storage dialogs, foreground notifications and Quick Settings Stop/setup.
- Add desktop status controls, persisted preferences/system fonts, preferred and per-address QR, tools text and private records.
- Provide Windows x86/x64 portable, modern/Ubuntu18 Linux AppImage, macOS x64/ARM64 application ZIP and Android APK without WebView2.
- Keep device, Windows execution, older macOS and signing limits explicit. [Details](docs/distribution/0.1.2-preview.5.md).

## 0.1.2 preview.4 — Slint native application

- Add ARM64 NativeActivity/Skia with Cupertino controls, bottom navigation, checked storage selection and native input dialogs.
- Add foreground Open/Stop notifications, Quick Settings Stop/setup, desktop status controls, tools text and private records.
- Fix the mobile scroll viewport to fill available height; verify bottom navigation and usable actions at three phone sizes.
- Provide Windows x86/x64 portable, modern/Ubuntu18 Linux AppImage, macOS x64/ARM64 application ZIP and Android APK without WebView2.
- Preserve native identities, existing preview signing and dependency licenses. [Details](docs/distribution/0.1.2-preview.4.md).

## 0.1.2 preview.3 — egui desktop evaluation

- Add egui/eframe0.38.1 Glow client: Home/Settings, folder/shortcuts, independent live permissions, address QR and interruption confirmation.
- Provide Windows x86/x64, modern Linux x64 and macOS x64/ARM64 ZIPs without WebView2.
- Keep English/session-only setup and missing mobile/tools/tray/selected-file features explicit.
- Linux interaction and Intel macOS window launch/quit pass; exact Windows runtime, macOS sharing and ARM64 execution remain open.
- Historical partial framework release; does not meet the new four-platform gate. [Details](docs/distribution/0.1.2-preview.3.md).

## 0.1.2 preview.2 — Slint compatibility evaluation

- Provide Slint Windows x86/x64 native ZIPs and a separate Ubuntu18/glibc2.27 AppImage.
- Verify AppImage Start/upload/download/Stop in a matching extraction-mode container.
- Retain modern Tauri packages separately; do not bundle a full WebView2 engine.
- Historical partial framework release; no Android/macOS packages. [Details](docs/distribution/0.1.2-preview.2.md).

## 0.1.2 preview.1 — application workflow

- Add Home/Settings, system directory shortcuts, selected-file sharing, per-address QR, host activity and tray controls.
- Add opt-in shared-text/local QR tools and Android notification/tile controls.
- Raise default upload ceiling from2GiB to1TiB; verify a3GiB integrity/range transfer.
- Provide Android, Windows x86/x64 portable, Linux AppImage/DEB, macOS and CLI packages. Rename command-line archives to cli; internal executable stays share-server.
- Keep native/device/signing limitations explicit. [Details](docs/distribution/0.1.2-preview.md).

## 0.1.1 — 2026-12-28

- Release the independent Rust service and static React manager with transitional Tauri delivery.
- Integrate renderer-free host, safe publication/cancellation, previews, permissions, compressed resources and platform directory/lifecycle behavior.
- Keep Slint optional and installed/device/store acceptance separate. [Details](docs/distribution/0.1.1.md).

## Earlier previews

| Version | Main changes | Guide |
| --- | --- | --- |
| 0.1.1 preview.6 | Folder memory/authorization, startup recovery and multi-platform packages | [Guide](docs/distribution/preview-0.1.1-6.md) |
| 0.1.1 preview.5 | Frosted sharing UI and local builds | [Guide](docs/distribution/preview-0.1.1-5.md) |
| 0.1.1 preview.4 | Theme switching and emulator checks | [Guide](docs/distribution/preview-0.1.1-4.md) |
| 0.1.1 preview.3 | Compact sharing action and quieter refresh | [Guide](docs/distribution/preview-0.1.1-3.md) |
| 0.1.1 preview.2 | Android background sharing and mobile controls | [Guide](docs/distribution/preview-0.1.1-2.md) |
| 0.1.1 preview.1 | Apple hosts, port fallback and neutral layout | [Guide](docs/distribution/preview-0.1.1.md) |
| 0.1.0 preview.2 | Android foreground preview | [Guide](docs/distribution/android-preview.md) |
| 0.1.0 preview.1 | Desktop preview | [Guide](docs/distribution/preview.md) |

Historical guides keep their original artifact and verification scope. They are not current support guarantees.
