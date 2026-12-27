# Platform readiness

Preview.6 source fixes Unix large-folder startup, moves initialization off the runtime thread, remembers native folder choices and defaults desktop sharing to LAN/QR. Android adds user-initiated external folder authorization and native selection; build100008. Ubuntu18.04/glibc2.27 service compatibility is verified separately from Tauri/WebKitGTK desktop support. See [preview.6](distribution/preview-0.1.1-6.md) for per-platform packages, signing and runtime limits.


Previous build checkpoint: [0.1.1-preview.5](distribution/preview-0.1.1-5.md) adds the frosted connection UI and locally built Intel macOS/iOS ARM64 plus Linux/Android ARM64 artifacts. Android and iOS artifacts are unsigned; compilation, package inspection and actual device/installation validation remain separate. See the release guide for exact scopes.

The preview.5 material/copy refinement uses semiopaque working surfaces and
bounded CSS backdrop blur on header/dialogs. Unsupported blur uses solid chrome;
increased contrast/reduced transparency removes blur and supplies opaque working
surfaces. Native WebView, target-device rendering/energy and assistive-device checks
remain independent of browser layout, keyboard and screenshot validation.

Released QR/primary-address/disclosure and startup-pixel refinements apply to the
shared Tauri WebView presentation. Browser interaction and screenshot inspection
validate that presentation separately from native IPC, physical scanning, installation
and device frame timing. The native host still supplies start-time IPv4 snapshots;
network events/classifiers and native launch artwork remain open. Existing preview.4
packages are unchanged.

The preview.5 material/copy source update passes all 154 Chromium browser cases,
static Next build and typecheck. Screenshots cover 320/390/1440px host layouts,
four Chinese themes, populated manager lists, address disclosure and QR enlargement.
The earlier connection update passed 62 Rust core and 37 native host tests on
Intel macOS; the material update changes no Rust code. Browser native-host cases
simulate Tauri IPC; they do not establish full native GUI, installed-package,
physical scanning or device-motion acceptance.

The project targets Windows, Linux, macOS and Android. Status distinguishes target compilation/tests, actual execution, installation, offline runtime, signing and store acceptance. Current 0.1.1 source is experimental; the current unified release is [0.1.1-preview.6](distribution/preview-0.1.1-6.md). Apple Silicon and Windows x86 retain their earlier packages. Earlier [desktop preview.1](distribution/preview.md) and [Android foreground preview.2](distribution/android-preview.md) have separate packages and validation scopes. Unreleased iOS source now has a private-storage foreground simulator composition; physical devices, scoped storage and signing remain separate.

The application displays **inout** while repository/distribution names retain `inout-next`. Stable desktop installer/package labels remain `Inout Next`; Android's label uses the display name. See [branding and identity](branding.md). [Desktop CI at c004d68](https://github.com/zocs/inout-next/actions/runs/43649949553) completes all five targets serially; all five CLI ZIPs and six native packages match its 35 tested web resources and expected architectures. The Android extension has 32 native and 91 Chromium cases, bounded index/Kotlin asset checks and actual release-APK HTTP/browser/lifecycle checks on an API 36 x86_64 emulator with 4 KiB pages. Earlier Windows VM checks cover the prior picker/manager/shutdown behavior and do not establish current diagnostic IPC or startup frame times on target devices.

| Target | Verified scope | Remaining work |
| --- | --- | --- |
| Linux x64 | Ubuntu22.04 core/native/browser checks; CLI ZIP, AppImage/deb, emitted identity and exported-resource/ELF inspection | Native GUI/device/installation and signing |
| Windows x64 | Core/native tests, strict Clippy, CLI ZIP/NSIS, emitted identity, native PE/GUI subsystem and resource checks; bounded Windows10x64 native picker/manager/writable file/shutdown operation | Installation/uninstall/upgrade, offline WebView2, signing; move/rename unsupported |
| Windows x86 | Actual `i686-pc-windows-msvc` core/native tests/builds, CLI ZIP/NSIS and PE/resource checks; x86 native picker/readonly manager/download/Range/stop/close on Windowsx64 | Actual32bit Windows OS, installation/offline/signing; move/rename unsupported |
| macOS ARM64/Intel | Preview.4 app/DMG resources/identity/CPU/system-import checks; Intel relocated window/native quit; ARM target compilation on Intel | ARM execution, full native controls, installation/upgrades, older-macOS, signing/notarization and store profile |
| Linux ARM64 | Planned target | Core/desktop artifacts and target runtime |
| Ubuntu18.04/glibc2.27 | Preview.6 x64 service ZIP built on Ubuntu18.04, maximum GLIBC_2.25; real HTTP/UI/transfers/Stop | Desktop WebKitGTK4.1 compatibility and installation remain separate |
| Android arm64/API24+ | Preview.4 signed direct100006 APK, 16,704,896bytes, min24/target36; exact resources/single ABI, signature continuity, 16KiB ELF/native ZIP alignment | Physical arm64, minimum-OS and16KiB runtime; two-device Wi-Fi; SAF/import/local manager, physical service/timeout/battery/upgrade validation, AAB/store acceptance |
| Android x86_64 | Both API36/4KiB emulator channels: authenticated transfers/Range, native copy/open, background continuity/destruction/recreation, notification Stop, persistence and incomplete-upload cleanup; ABBA theme measurements | Additional OS/WebView/device coverage, scroll/60fps acceptance and separate public ABI delivery |
| Android armv7 | Later ABI coverage | Build/package and target runtime following the initial arm64 preview |
| iOS/iPadOS | Local iOS 26.5 x86_64 iPhone and iPad simulator profiles: static Rust app, exact resources/system dependencies, three native-control tests covering transfers, keyed management, restart/Home and partial-upload Stop | Minimum/physical iPhone/iPad, security-scoped storage, IPv6, CJK/VoiceOver, signing/TestFlight/store validation |

## Current Android background source

Preview.4's same-emulator ABBA comparison reduces theme-change frame p95 from
220.1–220.9ms to84.0–85.6ms. Scroll remains variable, with no demonstrated gain
or60fps clearance. See [performance measurements](distribution/performance-testing.md).

Preview.4 theme/refresh source passes typecheck, static production
build and all140 browser cases, including layout, native actions, polling,
startup, language and themes. Three identical native status refreshes produce
zero additional React commits in the instrumented browser fixture; changed
settings still reconcile. Hidden-page polling and slow-query serialization
pass separately from real Android runtime tests. The signed preview.4 ARM64
direct APK includes this refinement with build100006 and the previous direct
package/certificate. No physical-device FPS/battery or installed-upgrade claim
follows from these checks.

Current [Android background source](distribution/android-background.md)
builds optimized x86_64 and ARM64 APKs with a private data-sync service, scoped
permissions and native alignment checks. It adds address open/copy/QR controls
and compact settings. Local tests pass 140 browser cases and native lifecycle
checks. Android runtime validation is separate; local macOS emulator startup
attempts do not establish a pass. Native Rust checks pass37 cases, including
service ownership, suspended listeners and current-address action boundaries.

[Current API 36 CI](https://github.com/zocs/inout-next/actions/runs/50355285103)
passes both preview/direct runtime suites with Activity destruction enabled,
native address actions, transfers, notification Stop, restart persistence and
incomplete-upload cleanup. Each channel passes over 30 seconds of background
status/Range sampling. Both ABIs/channels have actual optimized builds and
matching inspected APK checksums. Native Start/Stop widths measure389/384px on
the1080px emulator screen, with129px visible height. Physical ARM64, 16 KiB, minimum OS and
notification-denial/battery-policy tests remain open.

## Current Apple source checkpoint

The current Android connection/control source also passes Intel macOS app
build/resource inspection and relocated-window/native-exit checks, plus iOS
26.5/x86_64 build, installation and three native functional cases with no skips
or expected failures. The Intel DMG also builds and passes mounted-resource and
identity inspection. Both Apple apps match the 37-file / 1,121,740-byte export.
The ARM64 macOS target also compiles on Intel, and its DMG passes mounted
resource, identity, architecture and system-import checks. ARM Mac execution
remains unverified. These checks do not establish physical-device or
publisher-signing acceptance.

[0.1.1 preview.1](distribution/preview-0.1.1.md) packages come from
[six successful main CI stages](https://github.com/zocs/inout-next/actions/runs/49863694274).
The iOS arm64 job could not acquire a runner; an
[isolated Intel run](https://github.com/zocs/inout-next/actions/runs/49889938701)
passes build/install/three native tests on iOS 18.6 x86_64, using the same
36-file / 1,086,393-byte export and matching production source. Downloaded Intel
app/CLI runtime checks pass; ARM macOS remains target/package verification.

The macOS CLI passes 362 repeated-transfer cycles across 5 hours 3 minutes,
verifying 7,566,524,416 payload bytes with zero failures. iPhone endurance passed
23 cycles/69 cases before simulator control/keyboard-focus failures; a five-hour
iOS pass remains unestablished.

The earlier Intel macOS26.7.3 checkpoint passes62 core and34 native Rust tests
and both strict Clippy suites. Its app/DMG builds, exact36-resource and system-library inspection,
a relocated 1060×760 native window and native exit code zero pass. Full macOS
XCUITest is blocked by disabled system Automation Mode requiring local user
authentication. The launch probe does not establish picker/manager interaction.
The iOS 26.5 x86_64 iPhone and iPad simulator profiles pass three native functional
tests with the statically linked app. Physical iOS devices are unavailable at
this checkpoint.

The [Apple source guide](distribution/apple-preview.md) documents repeatable
build-and-test commands and separate gates. A configured iOS simulator CI
stage follows the existing serial macOS matrix; the earlier six-target CI
checkpoint is not evidence that the new stage has executed successfully.

## Runtime and packaging

The final application targets a Rust-rendered GUI; Next.js remains its HTTP/browser manager. Existing Tauri artifacts and target evidence are transitional. [Native GUI evaluation](native-gui.md) records egui/Glow and Slint/FemtoVG execution on Linux x86_64/X11/Intel only. No Windows/mobile/Apple replacement GUI is built or released. API24, selected-renderer i686, CJK/IME/accessibility, mobile lifecycle, offline/installed packages and store results require independent verification; Slint's API26 minimum is an unresolved product decision.

CLI ZIPs contain the compiled server, static `web/`, product metadata, licence and usage instructions. They do not require Node or Python. Native packages additionally require a platform webview: WebKitGTK4.1/GTK3 on Linux and WebView2 on Windows. Current Windows NSIS uses a downloadable WebView2 bootstrapper; it is not verified offline GUI distribution. See [package size and runtime](distribution/size-and-runtime.md).

Current Ubuntu22.04 native executables import GLIBC through2.34. This rules out a glibc2.27 claim for those executables and does not audit the minimum versions of every bundled/system dependency. AppImage size and a successful extraction do not establish old-distribution runtime compatibility.

Tauri's [Windows installer guide](https://v2.tauri.app/distribute/windows-installer/#building-for-32-bit-or-arm) supports32bit `i686-pc-windows-msvc`. Executing that binary on Windowsx64 is distinct from testing a32bit Windows OS. Linux32bit is not a declared target. Modern browser/System WebView requirements remain relevant to the static Next export.

Windows upload/copy publication requires a filesystem supporting hard links; file/directory move and rename are disabled. Linux/Android/Apple publication and moves require native exclusive rename support. Directory copying is unsupported. The Android preview uses the existing filesystem provider for app-private storage or an explicitly authorized external directory. Future SAF URIs require a separate adapter with truthful provider capabilities.

Android shares `files/shared`, separate from packaged runtime resources. The published 0.1.0-preview.2 requires keeping the app on screen and stops on Home/root Back. Current source adds foreground-service ownership across Activity suspension and recreation; Stop, task removal, process death and platform timeout end sharing. Saved files survive Stop, while clearing application data or uninstalling removes them. Another device's browser manages the share. Preview.6 adds authorized external-folder selection and remembers its path. A local manager remains unavailable.

## CI

Preview.5 source adds localized themes, optional-key writes, separate rename/delete flags and application-side atomic policy/transfer controls. Native live-setting UI and durable recovery are pending. Current source and earlier release checkpoints have separate CI results below; none establishes adoption of a new native renderer.

The [workflow](../.github/workflows/ci.yml) orders Ubuntu22.04 verification, Android arm64 packaging, Windows2022x86/x64 and native macOS15ARM64/Intel through one noncancelling queue and serial matrices. Android explicitly provisions command-line tools build13114758 through a fixed-commit setup action in an isolated SDK directory, then installs the pinned API/build-tools/NDK. It reuses that run's Linux-tested web export, verifies locked Cargo children and packages one optimized unsigned APK with manifest/resource/ABI/alignment checks. Direct preview signing follows artifact acceptance. macOS compiles once; only disk-image creation's resource-busy error permits up to three bundle-only attempts with retained logs. Other errors remain fatal. Resource/architecture/identity checks are separate from installed upgrades and device acceptance. The workflow does not declare LinuxARM64, Ubuntu18.04, signed iOS device/store or offline Windows GUI artifacts. Its new iOS stage builds and tests a simulator-only composition after macOS; remote execution remains pending.

[CI 43744797175 at abeabd1](https://github.com/zocs/inout-next/actions/runs/43744797175) completes all six targets successfully with no overlapping job intervals. Core tests pass on Linux60 / Windows52each / macOS58each; every desktop target passes 33 native tests and strict Clippy. Linux also passes 53 tool and 131 browser cases, streamed 128 MiB and relocated 8 MiB checks. Android passes seven Kotlin cases, two locked Cargo compilation children and inspection of its optimized unsigned arm64 APK. Five server ZIPs, six transitional desktop packages and that APK are checked against the run's exact 36-file / 1,084,607-byte export, including architectures/resources and emitted Debian/NSIS identity. [Earlier checkpoint package sizes](distribution/size-and-runtime.md) remain separate from published preview measurements. No new device, Rust-renderer, signing or store clearance follows from this CI checkpoint.

The published desktop preview.1 checkpoint executes 45 core tests on Linux, 37 on each Windows target and 43 on each macOS target, reflecting platform-specific cases; every desktop target passes 23 native tests and strict Clippy. Linux also passes 19 Python tool and 89 Chromium tests plus streamed 128 MiB and relocated 8 MiB integrity/clean-stop checks. Both macOS bundles succeed on their first attempt; the bounded retry policy has real-child-process tests but no resource-busy event occurs in that run.

[CI 43704226914 at 4dd4b51](https://github.com/zocs/inout-next/actions/runs/43704226914) completes all six targets serially for the Android extension. Core counts remain Linux45 / Windows37each / macOS43each; every desktop target passes 32 native tests and strict Clippy, including protected-upload-alias and Android/desktop exit regressions. Linux passes 53 tool and 91 browser tests, streamed 128 MiB and relocated 8 MiB checks. Android passes seven Kotlin tests, two actual locked Cargo compilation children and inspection of the optimized arm64 APK against its exact 35-file / 1,052,299-byte export. The accepted APK is then signed and reinspected for [preview.2](distribution/android-preview.md). Current desktop CI builds do not replace the separately published preview.1 packages or their earlier device/extraction evidence.

## Store channels

The [official-source requirements checked2026-11-14](distribution/store-readiness.md) and [privacy inventory](distribution/privacy-data-inventory.md) define early preparation. All channels still need actual candidate validation.

| Channel | Required platform evidence | Current boundary |
| --- | --- | --- |
| Google Play | Current targetAPI36 separately from minimumAPI24 goal; intended ABIs/16KB/AAB/device checks, SAF, correct FGS/local-network adaptation, signing/forms/testing | Signed direct dataSync APK and emulator checks; no AAB, Play enrollment/submission or store result |
| F-Droid | Free-software dependency/assets/tool inventory; actual clean-source Next/Rust/Gradle recipe, static version codes/tags and reproducible-signing attempt | Durable Android text scaffold and direct APK exist; no fdroiddata build/MR or reproducibility result |
| iOS/iPadOS App Store | Current Apple SDK/deployment floor, scoped documents, permitted foreground/finite sharing, IPv6/privacy/network grants, signed archive/TestFlight/device checks | Later native adaptation; no indefinite-background-server claim |
| Mac App Store | Independent sandbox/signing/provision profile, directory/bookmark scope, network grants, signed app/pkg and disclosures | Separate from direct-distribution DMGs; no store candidate |

SDK/policy requirements are rechecked before submission. Build/runtime readiness, signing continuity and store acceptance remain distinct.

Different Android package IDs can share FileInfra's signing certificate and install independently. The [0.1.1-preview.4 direct APK](distribution/preview-0.1.1-4.md) uses the canonical ID and a verified FileInfra certificate. The older `.preview` retains its separate certificate and data. No private keystore was exported; installed upgrades and Play/store signing remain separate. [Signing guidance](distribution/signing.md) distinguishes these channels.
