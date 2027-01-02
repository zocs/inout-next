# egui native comparison

This opt-in egui/eframe0.38.1 Glow client uses the independent Rust file service without WebView2. Current UI work prioritizes egui against the Tauri layout and FileInfra workflow; Slint interface work is paused. Historical preview.3 remains a desktop-only release; [preview.5](../../docs/distribution/0.1.2-preview.5.md) provides the previous four-platform comparison. [Alpha.1](../../docs/distribution/0.1.2-alpha.1.md) provides the current interface and a transitional unsigned iOS IPA; preview.6 retains its historical scope.

## Workflow

Share provides folder/file selection, system Downloads and detected common directories, independent permissions, an optional masked key and explicit Start/Stop. Selected files form a read-only namespace. Running sharing shows a preferred address/QR, expandable alternatives with per-address QR, a tools link, transfer receipts and private access records. Tools supports revision-checked text, Refresh/Send/Copy and local QR. Disabled tools have no action or routes. Stop clears session text and requires confirmation in the app.

Settings persists English/Simplified/Traditional Chinese, appearance, folder, permissions and the next-start file port. Keys are never saved. Files prefer7100 and optional tools7200; links use actual bound ports.

Alpha.1 refinements enable the tools page by default, persist explicit disablement and place Copy/Open in browser/QR buttons beside addresses with hover help. The desktop window uses the shared rounded icon. Nearby sharing actions, labelled shortcuts, Fluent switches and brief transitions honor Reduce motion. About starts with © 2027 Zachary Jiang.

## Android

ARM64 GameActivity supports external-path grants, paged directory/file selection, retained host ownership and foreground Open/Stop notifications. Sharing survives Home/Back/background; Back gestures move the task to the background without terminating the native event loop. Task removal and timeout stop sharing. Text/key editing uses native Android dialogs because direct egui IME composition is not accepted. Android currently selects one file per picker operation; desktop supports multiple files. The ARM64 development candidate has run on API36 with ARM64 emulator translation; physical ARM64 hardware, old Android, accessibility and power behavior remain open. A Quick Settings tile stops active sharing; inactive/cold use opens explicit setup.

Alpha.1’s Android APK uses FileInfra’s verified certificate. Earlier Debug-signed installations require backup/uninstall; uninstall removes app-private data. Package ID/version and non-signature content are unchanged. See [signing](../../docs/distribution/signing.md). Physical installation/upgrade remains unverified.

## Desktop and limitations

Published preview.6 Windows x86/x64 packages lack Common Controls v6 activation and fail to load TaskDialogIndirect on Windows 10 22H2. Alpha.1 embeds config/windows-native.manifest; Windows packaging checks the actual PE manifest. Both rebuilt architectures clear that loader failure in the VM, whose basic display adapter then fails OpenGL 2.0+ initialization. Run scripts/verify_native_egui_windows.ps1 with BinaryPath and a fresh ReportPath for target startup/idle-close evidence. Alpha.1 ships this fix; exact target GUI execution remains unverified.

Desktop uses egui widgets/system fonts, a responsive sidebar/toolbar and system pickers. Glow requires working OpenGL; no software renderer fallback is supplied. Native status menus provide Open/Stop/Quit and persisted closing-to-background. Intel macOS isolated-root sharing, ranges, background retention and tray controls pass. Linux AppImage extraction-mode transfers pass in modern/Ubuntu18 containers; Windows execution, physical shell support, older macOS and ARM64 execution remain open. Bundles are unsigned/not notarized; preserve existing native identity and signing channels. Retain [notices](THIRD_PARTY.md) and LICENSES.

## Build

Build the apps/web static export first. Desktop: cargo build --manifest-path apps/native-egui/Cargo.toml --release --locked. Android: python3 scripts/build_native_android.py --client egui --sdk <SDK> --target-dir <cache> --output <output>; the builder emits an unsigned ARM64 candidate, verifies the pinned Gradle wrapper and includes licenses. Align/sign with the established channel before distribution. Prefer sequential resource-limited Docker builds; new releases require Android, Windows x86/x64 portable, Linux AppImage, macOS Intel/Apple Silicon and iOS ARM64 IPA in the same release. The transitional iOS IPA requires self-signing; egui has no iOS adapter.

The trial imports renderer-free bridge/resource/folder/QR/preferences support from share-native-slint with toolkit features disabled. Its dependency graph contains no Slint renderer. Move shared support into an independent module before maintaining production clients. User-file operations and authorization remain behind host/storage contracts.
