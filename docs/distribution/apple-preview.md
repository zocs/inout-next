# Apple source preview and automatic validation

Current 0.1.1 uses Vite + React static pages, retains the existing resource paths and separates regular service delivery from transitional native hosts. See [current release scope](0.1.1.md). Historical package/device results below retain their original checkpoint scope.

The 0.1.1 preview source provides a transitional Tauri macOS host and an iOS
foreground host using the same Rust file service. Next.js remains the HTTP file
manager. These hosts do not adopt the planned Rust renderer. The current [preview.4](preview-0.1.1-4.md) publishes both macOS architectures;
older desktop and Android previews keep their earlier behavior; no iOS download or
store candidate is released.

## Sharing behavior

Current 0.1.1-preview.4 with theme-painting changes also builds on
Intel macOS and iOS 26.5/x86_64. Both apps contain the exact 37-file,
1,121,740-byte static export. iOS installs and passes three native tests with no
skips or expected failures. macOS passes relocated-window display and native
exit with code zero. The Intel DMG builds and its mounted app matches the same
resources and identity; these checks are separate from installation, full control
automation and publisher signing. Preview.4 also includes an ARM64 macOS DMG,
compiled on Intel and inspected for resources, identity, CPU architecture and
system imports. It has no Apple Silicon execution result.

Private hosts expose their fixed LAN mode without an unavailable network toggle; desktop retains the local/LAN choice.

The CLI and native setup default to **5050**, avoiding macOS's common port 5000
system-service conflict. Startup binds the requested port directly and retries
only address-in-use failures, advancing by one for at most 20 consecutive ports.
It never wraps beyond 65535. Port zero asks the OS for one available port.
Use the actual displayed or printed address. Native setup retains the successful
port for its next start; a failed start does not publish running settings.
Body-bearing HTTP/1.x error responses explicitly close their connections so
the next file operation establishes a fresh connection after a rejected upload.

macOS selects a folder through its native picker and offers an isolated local
manager. iOS shares only its own private Application Support directory. Its
packaged web resources are immutable and separate from shared files. iOS offers
no arbitrary-directory picker, file import or local manager. Connect using the
displayed network address from another device's browser. HTTP authentication
controls access but does not encrypt the connection.

Keep the iOS app on screen. Leaving the foreground closes the listener and
cancels incomplete work. Returning leaves it stopped until explicit Start;
saved files survive Stop and app recreation. No unlimited background sharing or
background mode is declared. System permission interruptions can also end the
foreground session; return to the app and explicitly restart.

## Build and automatically test

Use Rust 1.99.1, Node 26.13.1, Python 3.14, Xcode and XcodeGen 2.49.1. The local
checkpoint uses Xcode 26.6 with the iOS 26.5 SDK/runtime. iOS has a declared
deployment floor of 15.0, separately from testing its minimum runtime.

~~~sh
npm ci --prefix apps/web
npm ci --prefix apps/desktop
rustup target add x86_64-apple-ios
python3 scripts/verify_apple.py --platform ios --simulator <booted-iPhone-UDID>
~~~

On an Apple Silicon build host, install aarch64-apple-ios-sim instead. Obtain an
available identifier with xcrun simctl list devices available and boot it before
validation. The helper generates an ignored simulator-only Xcode project,
builds the Rust library with locked dependencies, links its static archive
explicitly, copies the exact web export, checks bundle identity and library
dependencies, installs the app, then runs XCUITest. It checks the structured
Apple test summary and requires all three cases to pass without skips or
expected failures. No Homebrew-only
physical-device tools, developer account or provisioning profile are required
for this simulator composition. It is separate from Tauri's standard device
project and a signed iPhone archive.

~~~sh
python3 scripts/verify_apple.py --platform macos
python3 scripts/verify_apple.py --platform macos --launch-only
~~~

The full macOS command additionally needs system UI automation authorization.
The launch-only command builds and checks the package, copies it to another
directory, checks a visible native window and requests native termination. It
does not establish picker, manager or setting-control interaction. Matching npm
commands are verify:ios, verify:macos and verify:macos:launch under apps/desktop.

By default each run builds the web export and creates a new ignored validation
directory. --reuse-web-export builds hosts against an already verified export;
--skip-build --app inspects and tests an existing matching package. --report-dir
must identify a new directory so earlier records are preserved. For browser
runs, PLAYWRIGHT_REPORT_DIR selects a separate report directory.

## Verified scope and remaining gates

The macOS CLI completed a 5-hour 3-minute repeated-transfer run: 362 cycles,
7,566,524,416 payload bytes verified and zero failures. This measures repeated
startup, streamed transfers, ranges and clean shutdown, not continuous peak load.
iPhone endurance passed 23 cycles/69 native cases before a simulator control/
keyboard-focus failure; it does not establish a five-hour iOS pass. Short iPhone
and iPad functional suites passed. The current iOS harness uses the default port
and reads its actual bound value instead of configuring it through the keyboard.

To compile an unsigned ARM64 device package without installing or executing it:

~~~sh
rustup target add aarch64-apple-ios
python3 scripts/verify_apple.py --platform ios --device-build-only
~~~

This mode uses the iPhoneOS SDK and checks the emitted package; its report
explicitly records that no native controls or physical device were tested.
A signed archive, provisioning and installed-device verification are separate.

On an Intel macOS 26.7.3 host, 62 core and 34 native Rust tests and both strict
Clippy suites pass. The earlier native .app/DMG build, exact 36-resource package check,
system-library dependency check, relocated 1060×760 window and native exit-code
zero check pass. Full macOS XCUITest is blocked because system Automation Mode
is disabled and enabling it requires local user authentication.
With ports 5050 and 5051 occupied, the real CLI defaults to 5052, serves its
status API and web page successfully, and exits cleanly on Ctrl-C. Its listener
port can then be reused.

The statically linked iOS 26.5 x86_64 simulator package passes three actual
native-control tests on both iPhone and iPad Pro 13-inch simulator profiles.
They cover 2 MiB upload/full-download/suffix Range bytes,
collision/traversal and unkeyed-delete rejection, keyed directory creation,
file copy/rename/delete, restart persistence, Home/listener closure/manual
restart, and Stop during an incomplete 16 MiB upload. That earlier checkpoint
used36 packaged web files matching its tested export byte for byte. Dynamic dependencies are Apple system
libraries, with no absolute build-directory Rust library.

The workflow schedules iOS after the serial macOS matrix, using checksum-pinned
XcodeGen and the Linux-tested export. For 0.1.1,
[main CI](https://github.com/zocs/inout-next/actions/runs/49863694274) passes all
six platform stages, while its iOS arm64 job cannot acquire a hosted runner.
[Isolated Intel CI](https://github.com/zocs/inout-next/actions/runs/49889938701)
passes iOS build, installation and all three native cases on an iPhone 16 Pro
iOS 18.6/x86_64 simulator. Its package matches the 36-file/1,086,393-byte export.
The [0.1.1 download guide](preview-0.1.1.md) separates delivered desktop packages
from simulator evidence and signing/device gates.

When arm64 hosted runners are unavailable, the manually dispatched
`apple-ios.yml` workflow can use an Intel runner. Supply the completed main CI
run ID containing the tested web export. It requires successful Linux export
checks and matching production source before downloading the export and running
the iOS build/install/three-case native suite. This isolated retry uses the same
repository-wide queue and preserves earlier desktop package checks.

Physical iPhone/iPad, Apple Silicon runtime, minimum iOS, real two-device Wi-Fi,
local-network denial/revocation, IPv6-only operation, CJK composing input,
VoiceOver, security-scoped documents, signing, installed upgrades, notarization,
TestFlight and store acceptance remain separate gates. No physical iOS device is
available at the local checkpoint. The [platform matrix](../platforms.md) and
[store requirements](store-readiness.md) keep these limits explicit.
