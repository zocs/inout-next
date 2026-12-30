# Changelog

## Unreleased

- Emit Android shared libraries only in the Android builder; desktop native clients use Rust libraries and portable application executables.

- Route Android directory/file enumeration through a private host/storage interface, with bounded pages and symlink exclusion. Add native Quick Settings Stop/setup tiles and the shared notification icon.

- Add native desktop service status with event wakeups, Open/Stop/Quit menus and persisted closing-to-background. Validate Intel egui isolated-root transfers and tray controls. Isolate native menu classes while preserving dependency licenses.

- Add Slint ARM64 Android NativeActivity, bottom Home/Settings navigation, external-path grants, paged file/folder selection, native text/key/port input and foreground notification ownership. Add macOS application packaging and shared modern/legacy AppImage packaging. Publication still requires all four platforms.

- Slint branch adds Home/Settings, selected-file sharing, per-address QR dialogs with focus return, detected shortcuts, native shared-text tools and private access records. Fix Home-key horizontal scrolling for ordinary clipboard selection. Existing release packages remain unchanged; four-platform/background gates remain open.

- Develop separate Slint/egui preview branches against the Tauri layout and FileInfra functional baseline. Share read-only selected-file commands, private activity snapshots and revision-checked native tools text; retain four-platform publication gates.

- Remove BUILD-INFO.json release attachments. Keep detailed build metadata local; release notes and SHA256SUMS.txt describe distributed files.

- Standardize README, public documentation and release notes around usage, packages, validation and limitations.
- Require Android, Windows, Linux and macOS application packages in every new release, including previews. Missing platforms block publication.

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
