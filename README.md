# inout

Preview.6 source fixes Unix large-folder startup, moves initialization off the runtime thread, remembers native folder choices and defaults desktop sharing to LAN/QR. Android adds user-initiated external folder authorization and native selection; build100008. Ubuntu18.04/glibc2.27 service compatibility is verified separately from Tauri/WebKitGTK desktop support. See [preview.6](docs/distribution/preview-0.1.1-6.md) for per-platform packages, signing and runtime limits.


Previous build checkpoint: [0.1.1-preview.5](docs/distribution/preview-0.1.1-5.md) adds the frosted connection UI and locally built Intel macOS/iOS ARM64 plus Linux/Android ARM64 artifacts. Android and iOS artifacts are unsigned; compilation, package inspection and actual device/installation validation remain separate. See the release guide for exact scopes.

Preview.5 connection refinements put a larger QR and its primary address first.
The current UI uses Fluent/macOS inspired frosted surfaces and concise status
labels. Expand **About sharing** for storage, port and lifecycle guidance;
Start/Stop appears before the settings, without covering other controls.
Expand **Network addresses** to choose another primary address; **Enlarge QR code**
opens a scan view. The choice stays within the active session and does not change
the listener. Startup uses a brief pixel signal with reduced-motion support and
no added waiting time. These changes are not included in preview.4 packages.

An independent Rust HTTP file service, a static Next.js file manager, and Tauri desktop/Android/iOS hosts. Share a folder on desktop or app-private files on Android, then browse, upload, download or manage them from another device's browser. Product branding, storage providers, feature modules and native lifecycle have separate interfaces. The app is **inout**; the repository and distribution slug remain **inout-next**.

The planned application uses a Rust-rendered native GUI, with Next.js retained for the HTTP/browser manager. Existing Tauri packages are transitional previews. [Native GUI evaluation](docs/native-gui.md) compares egui, Slint and Iced, records an exploratory Linux measurement and defines the target/input/accessibility gates before adoption.

Current source is experimental **0.1.1**. Download [preview.6](docs/distribution/preview-0.1.1-6.md) for macOS Intel, iOS ARM64 unsigned, Android ARM64 development-signed, Linux x64 desktop/server and Windows x64 packages. Apple Silicon and Windows x86 retain earlier previews. Runtime, physical-device, installed-upgrade and signing/store scopes are recorded per platform; no stable release is published yet.

- [中文说明](README_zh.md)
- [Documentation index and current checkpoint](docs/README.md)
- [Requirements](docs/requirements.md) · [Roadmap](ROADMAP.md) · [Platforms](docs/platforms.md)
- [Architecture](docs/architecture.md) · [API v1](contracts/api-v1.md) · [Modules](docs/modules.md)
- [Branding](docs/branding.md) · [Design system](DESIGN.md) · [Package size and runtime](docs/distribution/size-and-runtime.md)
- [Sharing addresses, QR and network recommendations](docs/network-selection.md)
- [Native GUI candidates and performance gates](docs/native-gui.md)
- [App store preparation](docs/distribution/store-readiness.md) · [Privacy data inventory](docs/distribution/privacy-data-inventory.md)
- [Signing and application identity](docs/distribution/signing.md)

## Run the file service

Rust 1.99.1 and Node 26.13.1 are pinned for building. Python scripts generate configuration, package artifacts and run checks. The delivered CLI and exported pages require neither Node nor Python.

```sh
npm ci --prefix apps/web
npm --prefix apps/web run build
cargo run -p share-cli --locked -- \
  --root /path/to/shared-folder --web-dir apps/web/out \
  --listen 127.0.0.1:5050
```

Open `http://127.0.0.1:5050`. The selected folder must exist and must be separate from the exported UI assets. The default is read-only. Ctrl-C stops the service.

Add `--writable` to explicitly allow uploads, directory creation and supported rename/move/copy operations without requiring an access key. Published-file deletion remains disabled without a key. To protect all file access and enable deletion, create a private key outside the shared folder, read it locally, and enter it in the browser:

```sh
python3 scripts/create_key.py ./access.key
cargo run -p share-cli --locked -- \
  --root /path/to/shared-folder --web-dir apps/web/out \
  --listen 0.0.0.0:5050 --writable --key-file ./access.key
```

Other devices use the sharing computer's LAN address. An access key protects all file APIs when configured. HTTP does not encrypt the key or transferred files. Select `--modules files` to disable upload and management routes. Run `share-server --help` for transfer limits and alternate product configuration.

Current source includes English, Simplified Chinese and Traditional Chinese, system-language selection and four local themes, with neutral Slate/Indigo as the default. Changing language/theme preserves file and transfer state. These features and the optional-key write policy are included in preview.4. Older downloads retain their documented behavior.

## Use the desktop host

Install the Tauri prerequisites for your platform, then:

```sh
npm ci --prefix apps/desktop
npm --prefix apps/desktop run dev
```

The desktop host selects a folder through the native dialog, configures local or LAN access and write permissions, generates an optional access key, starts/stops the shared Rust service and opens its file manager. Reloaded controls display the effective running settings; the status never returns the access key. Closing the manager stops sharing.

The Rust service library supports atomic runtime permission/key updates and bounded transfer observations. Already-admitted work retains its policy snapshot. Native live-setting controls and browser transfer ownership through authentication changes remain pending; the current host still changes access settings between service sessions.

The reusable dot-matrix wordmark follows the configured product name. Startup uses a light transition driven by actual readiness, with reduced-motion support and no minimum loading delay. Cleanup follows computed CSS timing with a one-second ceiling; ready controls remain usable throughout the exit.

For temporary local diagnostics, activate the app-name button five times within five seconds in the native host. The panel tunes download buffers from 16 to 128 KiB in 16 KiB steps (default 128 KiB) and runs one read-only loopback timing sample against a relative shared-file path. Tests use 1/2/4/8 connections, read at most the first 64 MiB and time out after 30 seconds. Choose a nonempty file with at least one byte per connection. Existing downloads keep their original buffer. Cancel stops a test; closing diagnostics or stopping sharing restores defaults. These measurements describe the sharing device, rather than another device's network speed. Native diagnostics are unavailable to the HTTP file-manager window.

Linux production compilation:

```sh
npm --prefix apps/desktop run tauri -- build --no-bundle -- --locked
```

## Use the Android preview

[Preview.4](docs/distribution/preview-0.1.1-4.md) reduces repeated painting during
theme changes and retains compact Start/Stop, status refresh and vector QR.
Its signed direct APK uses build100006 with the previous direct package and
certificate. Theme-change emulator p95 improves by about61%; scroll still has
no demonstrated gain. Older `.preview` data remains separate.

Current [Android background-sharing source](docs/distribution/android-background.md)
adds a foreground service with notification Stop, browser/copy/QR connection
actions and compact mobile settings. Published older previews retain their
earlier foreground-only scope.

The Android host defaults to app-private storage and can select an external folder after file-access authorization. A browser on another device manages the share. Enable uploads/management and generate an access key, then start sharing and use a displayed local-network address. Uploaded files survive Stop, restart and Activity recreation; clearing app storage or uninstalling removes them. Preview.6 includes a native folder picker with paged directory lists; file-import UI and a local manager window remain open.

The published 0.1.0-preview.2 requires keeping the app on screen: Home or system Back stops sharing, and returning requires explicit Start. Current source adds a foreground service and notification Stop; its background and device validation is recorded in the [background guide](docs/distribution/android-background.md). SAF directory grants remain pending. Earlier preview channels use the independent `io.github.zocs.inoutnext.preview` installation ID and retained preview certificate. The explicit canonical direct channel installs separately, with no automatic file migration.

## Apple builds and automatic tests

[0.1.1 preview.1 downloads and usage](docs/distribution/preview-0.1.1.md) include
five CLI ZIPs and six desktop packages. Six main CI stages pass; the separate
iOS Intel fallback passes three native cases on an iOS 18.6 simulator.

The 0.1.1 preview includes the Apple and layout updates below. The macOS CLI
passes a 5-hour 3-minute run with 362 verified transfer cycles and zero failures.
iPhone/iPad short functional suites pass; prolonged iOS automation remains
limited by simulator control/focus failures.

The current Apple source and preview.4 macOS packages default to port **5050**. An occupied port advances
by one, with at most 20 consecutive bind attempts; native setup retains the
successful port for the next start. Always use the actual displayed address.
Rejected uploads explicitly close HTTP/1.x connections so subsequent operations
can establish a fresh connection.

macOS builds an app/DMG and passes a relocated-window/native-quit probe. The iOS
15+ composition uses private app storage and stops sharing when backgrounded;
its iOS 26.5 x86_64 simulator package passes actual native transfers, keyed file
management, restart and incomplete-upload cancellation tests. It is statically
linked and imports only Apple system libraries. Signing, physical devices,
security-scoped folders, IPv6 and store acceptance remain separate.

Run python3 scripts/verify_apple.py --platform macos or --platform ios --simulator
with a booted iPhone identifier. --launch-only provides the bounded macOS
window/relocation/quit check when system UI automation is unavailable. The
[Apple guide](docs/distribution/apple-preview.md) documents prerequisites, npm
commands, the configured serial iOS CI stage and exact verification limits.
Default colors use Radix Slate/Indigo references; grouped settings and adaptive
columns follow the documented SwiftUI and shadcn references in [DESIGN.md](DESIGN.md).

## Build and verify

```sh
python3 scripts/sync_product.py --check
python3 -m unittest discover -s tests -v
npm --prefix apps/web run typecheck
npm --prefix apps/web run build
cargo fmt --all -- --check
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo test --workspace --locked
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo build -p share-cli --locked
npm --prefix apps/web run test:e2e
python3 scripts/verify_runtime.py --mib 128
```

Browser tests use Chromium and the actual Rust service/filesystem. Native command-boundary fixtures are separate from target-device tests. Install Chromium locally or run `npx playwright install --with-deps chromium` from `apps/web`; `PLAYWRIGHT_CHROMIUM_EXECUTABLE` selects another installed binary.

The Android extension adds real asset/index, Kotlin filesystem, private-host and foreground-lifetime checks to the existing core/browser coverage. Actual release-APK tests cover authenticated HTTP operations, browser uploads/downloads, listener closure, restart persistence and Activity lifecycle. These emulator checks are separate from physical-device and store acceptance. The earlier checksum-verified core comparison measures the 128 KiB buffer and same-handle ranges against the earlier engine and FileInfra's shipped dufs. The [size/runtime report](docs/distribution/size-and-runtime.md) records download timings, concurrent-range memory costs and localhost sampling limits; it makes no GUI or physical-LAN performance claim.

[Desktop checkpoint c004d68](https://github.com/zocs/inout-next/actions/runs/43649949553) passes all five targets serially. Its five CLI ZIPs and six native packages match the expected executable architectures and all 35 tested web resources; emitted Debian and Windows installer identity checks also pass. Package verification remains separate from installed/device/offline/signing readiness.

The [GitHub workflow](.github/workflows/ci.yml) has one repository-wide queue: Linux verification, Android arm64, Windows x86/x64, then macOS arm64/x64 and the configured iOS simulator stage; every matrix has `max-parallel: 1`. Android reuses the Linux-tested web export, builds an optimized unsigned APK with locked Cargo children, and checks its manifest/resources/ABI/ELF/native ZIP alignment. Direct preview signing follows artifact acceptance. macOS compiles once, then permits at most three total bundle attempts for the specific `hdiutil create` resource-busy error; other errors remain fatal. Offline Windows packages remain a separate milestone.

Android preview.2 comes from [CI 43704226914 at 4dd4b51](https://github.com/zocs/inout-next/actions/runs/43704226914), with all six targets passing serially. The signed arm64 APK is 15.39MiB; its [guide](docs/distribution/android-preview.md) records exact bytes/checksums, 32 native tests per desktop target, 53 tool/91 browser/seven Kotlin cases and the separate emulator runtime evidence.

The earlier localization/live-policy source checkpoint passes [CI 43744797175 at abeabd1](https://github.com/zocs/inout-next/actions/runs/43744797175) across all six serial targets. Every desktop target passes 33 native tests; Linux also passes 53 tool and 131 browser cases, and Android passes seven Kotlin cases plus locked arm64 compilation and actual APK inspection. The five server ZIPs, six desktop packages and unsigned APK match that run's 36 tested web resources. [Platform status](docs/platforms.md) records core-test counts and remaining device gates; [package measurements](docs/distribution/size-and-runtime.md) distinguish this checkpoint from the published previews.

```sh
cargo build -p share-cli --release --locked
python3 scripts/package_portable.py --binary target/release/share-server \
  --target linux-x64 --output .local/packages
```

The ZIP contains the stable server binary, built `web/`, product metadata, license and usage instructions; it excludes private keys and build tools. Native bundles and portable CLI packages have separate runtime requirements.

## Store distribution preparation

Google Play, F-Droid, iOS/iPadOS App Store and Mac App Store have separate dated requirements and acceptance gates in the [store research](docs/distribution/store-readiness.md). Android preparation includes the current API 36 submission floor, native 16 KB operation, SAF directory grants, correctly owned foreground services and a real F-Droid source-build recipe. The foreground APK preview does not clear these store gates. Apple preparation separates foreground iOS sharing from Mac App Store sandboxing, signing and privacy requirements. Stable app identity, independent build numbers, signing continuity, dependency licences and truthful data/transport disclosures are planned from the start. iOS and store acceptance remain pending.

## Current boundaries

There is no dufs dependency, copied server or sidecar. Next.js exports static assets; Rust implements the file operations. Configuration and compiled module interfaces provide replaceable components; a dynamic third-party plugin ABI is not implemented. Display branding comes from `product.json`, while `config/native-identity.json` preserves native package/install names and the explicit WiX upgrade UUID. Window/browser names and portable filenames can change while OS installation labels remain stable; changing installation identity requires a deliberate migration.

Uploads default to a 2 GiB limit and stream continuously; resume and crash recovery are unfinished. Directory copying is unsupported. Windows file/folder move and rename are conservatively disabled until a validated exclusive implementation exists; uploads/copies require a filesystem supporting hard links there. Linux/Android/Apple publication and moves require native exclusive rename support. Root mutation, traversal, symlink sharing and implicit overwrite are rejected.

Empty reserved `INOUTTMP` directories persist physically after transfers to avoid races between concurrent uploads. Public listings hide them, and cancellation removes unpublished files. A process or OS crash can leave internal files; recovery is a later milestone.

Public UI assets are provider-approved immutable snapshots, bounded to 128 MiB/10,000 files, depth 128, with Unix hard-link/ancestor checks and bounded Linux mount-topology checks. Windows retains the 100,000-entry shared scan. Initialization runs on blocking workers and rejects unprovable resource isolation; API-only CLI operation can omit `--web-dir`. Filesystem ranges seek on the original opened handle; stream-only providers keep forward-reading support. Complete ETag/If-Range validation and durable resume are unfinished. Some filesystem work is synchronous, sessions are process-local, and HTTPS reverse proxies need a future explicit origin policy. See [platforms](docs/platforms.md) for support boundaries.
