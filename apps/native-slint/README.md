# Slint native client

## Development direction

Slint is the selected primary client direction. The current Tauri preview is the layout/feature reference; FileInfra defines the minimum functional baseline. egui remains a separate comparison branch.

The sharing application uses Slint widgets and serves embedded static pages to receiving browsers. It does not use WebView2 or bundle a browser engine.

## Current source workflow

Home contains folder/file selection, detected common directories, independent permissions and Start/Stop. First launch prefers available Downloads; saved explicit folders win. Selected files are session-only, read-only and exclude siblings. Choose a folder to return to folder mode.

Settings contains language, theme and About. Each network address opens its own QR without changing the preferred connection; closing returns focus. Secondary addresses fold. Enabled tools expose a native text workspace and browser tools URL using the actual port. Refresh observes text; Send checks its revision. Stop clears shared text.

Access records and transfer receipts are bounded and remain after Stop; the next session resets them. Published means saved on the sharing device; Served does not confirm receiver saving. Stop/close confirms interruption and owns cleanup. Diagnostics remain explicit and local.

Preferences save validated folder/port/language/theme/permission drafts, never keys. The key field protects Copy/Cut/PRIMARY exports. System fonts, graphics, clipboard and folder dialogs remain dependencies.

## Android adapter

Android uses NativeActivity/Skia with bottom Home/Settings navigation and shared semantic theme tokens. System Downloads is the first default; the paged picker selects folders or one file. External-path grants are checked before Start. Key/text/port editing uses native dialogs and preferences exclude keys. A retained host survives Home/Activity changes; foreground Open/Stop notifications use actual bound addresses and generation checks. Task removal/timeout stops owned sharing. A Quick Settings tile stops active sharing; inactive/cold use opens explicit setup. Physical-device behavior, old Android and accessibility acceptance remain open.

Build an unsigned ARM64 candidate with python3 scripts/build_native_android.py --client slint --sdk <SDK> --target-dir <cache> --output <output>. Align/sign using the established channel before distribution. No new release is available until the complete four-platform application set is ready.

## Downloaded packages

[Preview.2](../../docs/distribution/0.1.2-preview.2.md) contains older Windows x86/x64 ZIPs and an Ubuntu18 AppImage. Those packages do not include these newer branch changes and lack Android/macOS. They remain historical partial trials.

All new releases must contain Android, Windows, Linux and macOS applications. Current source has an ARM64 Android adapter; native status menus and persisted closing-to-background are implemented; [preview.4](../../docs/distribution/0.1.2-preview.4.md) provides the four-platform packages; target/device/signing limits remain explicit.

## Build and verify

Build apps/web first, then:

    cargo build --manifest-path apps/native-slint/Cargo.toml --release --locked
    cargo test --manifest-path apps/native-slint/Cargo.toml --locked
    cargo clippy --manifest-path apps/native-slint/Cargo.toml --all-targets --locked -- -D warnings

Use --no-default-features for renderer-free support tests. Desktop prefers FemtoVG; Windows enables a software fallback. GUI builds require the complete static export.

Current layout tests cover navigation, permission drafts, QR ownership and supported themes/locales. Actual device input/rendering, installation and signing are separate. Detailed evidence remains local.

## License and limitations

Application source is MIT; retain [dependency notices](THIRD_PARTY.md), [Slint licence](LICENSES/Slint-Royalty-free-2.0.md) and public-resource notices. About includes Slint attribution.

HTTP does not encrypt files or keys. The default file port is7100 and tools7200; links show actual ports. Default upload limit is1TiB. Durable resume, crash history and physical-device acceptance are not established.
