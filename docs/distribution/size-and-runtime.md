# Package size and runtime

Current release measurements are in [preview.4 packages](#011-preview4-packages-and-ui-measurements).
Earlier tables retain their own source/export and runtime scope.

Measurements record experimental checkpoints from 2026-11-15–16, with desktop-package comparisons against [FileInfra 0.5.13](https://github.com/zocs/FileInfra/releases/tag/v0.5.13). Sizes use MiB (1,048,576 bytes). Archive size, uncompressed executable size, system dependencies and process memory are different quantities. Local builds and verified CI packages are identified separately below. [Desktop preview.1](preview.md) and [Android preview.2](android-preview.md) distribute separate verified CI packages; no stable release is published yet.

## Local desktop checkpoint

The Linux x64 desktop checkpoint uses Rust 1.99.1 and Node 26.13.1. Its export and executables were verified together, including a relocated CLI ZIP and a streamed 128 MiB runtime check. These measurements precede the Android adaptation; the Android APK and its own export are measured separately below.

| Item | Bytes | MiB |
| --- | ---: | ---: |
| Static Next export, 35 files | 1,050,698 | 1.00 |
| Uncompressed Rust CLI | 3,977,248 | 3.79 |
| Uncompressed Tauri native executable | 15,213,808 | 14.51 |
| CLI + static web ZIP | 1,721,866 | 1.64 |

The export grew by 22,310 bytes compared with the earlier 32-file export. The CLI and pages deliver no Python or Node runtime. The native executable excludes external webview libraries and is not an AppImage-size measurement. An older local native executable has insufficient build provenance for attributing growth specifically to diagnostics or branding; total native diagnostics memory and startup frame times remain unmeasured.

## Verified CLI delivery

[Desktop CI at c004d68](https://github.com/zocs/inout-next/actions/runs/43649949553) passed all five serial targets. These downloaded packages were checked against that run's own 35-file, 1,050,660-byte web export, including executable architecture, archive contents and hashes.

| Target | CLI + static web ZIP | Uncompressed server executable |
| --- | ---: | ---: |
| Windows x86 | 1.36MiB | 2.23MiB |
| Windows x64 | 1.45MiB | 2.76MiB |
| Linux x64 | 1.61MiB | 3.79MiB |
| macOS ARM64 | 1.50MiB | 3.27MiB |
| macOS Intel | 1.53MiB | 3.24MiB |

Each archive includes35exported web resources totalling1.00MiB before compression, product metadata, licence and instructions. It contains no Python scripts, Node executable or node_modules. The Rust service and static pages need neither Python nor Node at runtime.

For context, [dufs0.47.0](https://github.com/sigoden/dufs/releases/tag/v0.47.0) Windowsx64 ZIP is1.68MiB and Linuxx64-musl tar.gz is1.96MiB. Different compression formats, libc targets and feature sets prevent treating these sizes as an exact feature-parity comparison. A modern static Next page does not require delivering a Next server.

## Verified native packages

The six desktop packages come from the same c004d68 CI checkpoint. Extraction verifies the native CPU/subsystem and every packaged web resource; it is separate from installing or running the GUI on a device. Both macOS bundles succeeded on their first packaging attempt, so that run does not demonstrate an actual resource-busy recovery. The Android row comes from preview.2's separately accepted [CI at 4dd4b51](https://github.com/zocs/inout-next/actions/runs/43704226914), followed by direct preview signing.

| Platform / package | inout-next 0.1.0 checkpoint | FileInfra0.5.13 | Runtime distinction |
| --- | ---: | ---: | --- |
| Windows x64 installer | 2.90MiB | 11.39MiB | Tauri uses system WebView2; current NSIS downloads its bootstrapper. FileInfra includes Flutter runtime |
| Windows x86 installer | 2.72MiB | No corresponding asset | Earlier 32bit target operation on Windowsx64 is verified;32bit OS/installation/offline remain separate |
| Linux x64 deb | 4.42MiB | 9.63MiB | Tauri declares system WebKitGTK4.1/GTK3 dependencies; package size excludes their installation cost |
| Linux x64 AppImage | 79.06MiB | 22.41MiB | Current Tauri bundle includes a large WebKitGTK/JavaScriptCore/GTK/ICU library closure |
| macOS Intel native archive | 4.25MiB DMG | 20.03MiB ZIP | Different archive formats; Tauri uses Apple's system webview |
| macOS ARM64 DMG | 4.16MiB | 19.93MiB ZIP | Different archive formats and native runtimes |
| Android arm64 APK | 15.39MiB signed CI foreground preview | 11.14MiB | Different feature sets; Tauri uses Android System WebView, and physical arm64 is unverified |

FileInfra's Windowsx64 portable **GUI** ZIP is15.42MiB; it is not equivalent to the1.45MiB inout-next **CLI** ZIP. The former contains a20.29MiB uncompressed Flutter engine,6.72MiB Dart AOT application and5.23MiB dufs library, plus plugins/assets/runtime files. The inout-next uncompressed Windows native executable is11.44MiB forx64 and9.07MiB forx86, plus static resources and external WebView2 requirements. Extraction does not establish offline GUI portability.

That Linux AppImage's logical regular-file inventory totals approximately258.03MiB before SquashFS compression. Its largest libraries are WebKitGTK85.84MiB, JavaScriptCore32.20MiB and ICU data28.12MiB; the native executable is14.81MiB. The static Next export is1.00MiB. Library packaging, compression/deduplication and compatibility strategy need independent work; shrinking a package by omitting a required runtime does not establish a working portable artifact.

## Android foreground preview

The distributed optimized arm64 APK includes the private-storage, resource, ProGuard, inset and lifecycle corrections. [CI 43704226914](https://github.com/zocs/inout-next/actions/runs/43704226914) builds it from `4dd4b51` using that run's tested web export. Its measured signed size is **16,135,122 bytes (15.39 MiB)**, with one **13,216,272-byte Rust library** and **35 raw web resources totalling 1,052,299 bytes**. The APK uses Android System WebView and contains neither a Node nor Python runtime. Signing preserves the original archive payloads; exact package and certificate checksums are in the [Android guide](android-preview.md).

Separate local validation builds measure 16,151,507 bytes (15.40 MiB) for signed arm64 and 15,553,488 bytes (14.83 MiB) for signed x86_64, with their own 35-file / 1,052,337-byte export. The x86_64 APK is used for API36/4 KiB emulator execution with the same application code. ABI/compiler/package differences prevent treating it as the delivered arm64 APK or a physical-device memory/throughput measurement. All three APKs pass exact resource, single-ABI, manifest, retained-preview-signature and 16 KiB ELF/native ZIP alignment checks; these checks do not establish 16 KiB runtime operation. FileInfra0.5.13's arm64 APK is 11.14 MiB, but native/background/storage features differ and no matched mobile performance comparison has been performed.

## Current core measurements

Three rotating rounds used a fresh process for each of four engines on one Linux x64 host: 12 processes in total. Each used authenticated localhost HTTP, a 1 MiB warmup, 128 MiB upload/full download, a 37-byte suffix, and reassembled downloads over 1/4/8 single-range connections. Deterministic indexed SHAKE-256 blocks avoided repeated aligned contents; every uploaded file, full download, suffix and reassembled range body passed integrity checks. All test processes, listeners and temporary fixtures were removed. FileInfra's released `libdufs.so` ran in a minimal C FFI host; neither Flutter nor Tauri GUI was running.

| Median of 3 samples | Earlier 4 KiB engine | Buffer-only 128 KiB experiment | Current 128 KiB + same-handle seek | FileInfra bundled dufs |
| --- | ---: | ---: | ---: | ---: |
| 128 MiB upload, seconds | 0.098348 | 0.107092 | 0.107404 | 0.452953 |
| 128 MiB full GET, seconds | 0.411646 | 0.086644 | 0.063696 | 0.094227 |
| Full GET server CPU, seconds | 0.50 | 0.08 | 0.07 | 0.10 |
| 37-byte suffix, seconds | 0.271843 | 0.247098 | 0.012311 | 0.012731 |
| Warmed server RSS, MiB | 7.05 | 7.38 | 7.38 | 7.13 |
| Sampled peak RSS, MiB | 8.83 | 12.57 | 14.88 | 10.06 |

| Reassembled 128 MiB range download, seconds | Earlier engine | Buffer-only experiment | Current engine | FileInfra bundled dufs |
| --- | ---: | ---: | ---: | ---: |
| 1 connection | 0.526513 | 0.073184 | 0.068066 | 0.463366 |
| 4 connections | 0.335631 | 0.259625 | 0.048639 | 0.169106 |
| 8 connections | 0.411770 | 0.278825 | 0.036337 | 0.172940 |

The smaller earlier read batches increased download work. Raising capacity improved full GET, but a buffer-only change still read and discarded high-offset prefixes. Positioning the original filesystem handle removes that prefix work and improves suffix/parallel ranges without reopening a pathname. Stream-only providers retain bounded forward reading. A separate 45-process sweep evaluated 16–128 KiB in 16 KiB steps plus the 4 KiB baseline before selecting the default.

These are cache-warm localhost samples, not universal speed guarantees. The earlier engine is an Ubuntu 22.04 CI build; the experiment and current engine use the same local compiler/profile. Authentication and filesystem/publication semantics differ between projects. Sampled peak RSS covers the workload including eight concurrent ranges and is higher in the current engine: larger per-request buffers have a real memory cost. Matching warmed RSS for the experiment and current CLI assesses the core control path, not the native diagnostics panel's total overhead.

The built-in native test separately caps reads at 64 MiB and provides a local timing sample, not this checksum-verified comparison. Tauri GUI startup, total application/child-webview memory, native IPC, physical LAN, cold disk, slow clients and mobile performance still need matched target measurements. FileInfra's server already uses Rust; replacing its Flutter shell does not itself accelerate file transfers. ETag/If-Range validation, durable resume and feature/platform parity remain incomplete.

## Earlier localization source web export

The locally verified localization/permission integration exports 36 files totalling 1,084,605 bytes. JavaScript totals 1,011,194 raw bytes and 312,634 gzip bytes, measured separately per file. The same export passes 131 Chromium cases, including locale/theme changes during a real upload and public-write/action-visibility checks. These figures describe that earlier local source export; the earlier release-package measurements above retain their own exports and provenance.

## Earlier localization CI packages

[CI 43744797175 at abeabd1](https://github.com/zocs/inout-next/actions/runs/43744797175) completes all six serial targets on 2026-11-16. Its own tested export has 36 files / 1,084,607 bytes, including 1,011,196 raw JavaScript bytes and 312,635 gzip bytes measured separately per file. The source passes 131 Chromium cases, with no skipped, unexpected or flaky results. Downloaded packages are checked against this export, separately from the local export and earlier releases above.

| Target | CLI + static web ZIP | Transitional native package |
| --- | ---: | --- |
| Linux x64 | 1.64MiB | 4.46MiB deb / 79.10MiB AppImage |
| Windows x86 | 1.39MiB | 2.74MiB NSIS installer |
| Windows x64 | 1.49MiB | 2.94MiB NSIS installer |
| macOS ARM64 | 1.53MiB | 4.20MiB DMG |
| macOS Intel | 1.55MiB | 4.28MiB DMG |
| Android arm64 | — | 15.35MiB unsigned APK |

The unsigned APK is **16,099,144 bytes**, with one 13,254,104-byte arm64 Rust library and the same 36 indexed web resources. Exact manifest, single-ABI, ELF/native ZIP alignment and two locked compilation children pass inspection; signature/install/device/16 KiB runtime acceptance is separate. The desktop packages still use Tauri and their platform webviews, with the same dependency/offline/old-Linux boundaries above. These CI artifacts belong to an earlier source checkpoint; the separately signed 15.39MiB Android preview.2 and published desktop preview.1 retain their own package provenance.

## Rust-rendered GUI evaluation

The [native GUI evaluation](../native-gui.md) records a separate exploratory Linux x86_64/X11/Intel comparison of egui 0.37/Glow and Slint 1.18.1/FemtoVG. Both throwaway fixtures use the real Rust service, the same optimized profile and 10,000 filename rows with system-font fallback. Thirty warm launches and six checksum-verified, deliberately throttled 64 MiB workloads passed.

Populated render-callback medians are 125.96/181.08 ms, before OS presentation. Single-executable ZIPs are 5.01/7.85 MiB and idle process PSS is 46.32/48.09 MiB. These are concrete probe measurements, excluding static Next assets, external libraries/fonts, installed runtime cost and complete GPU allocations. Selected font faces/layouts and active render cadence differ; there is no normalized FPS/CPU ranking, cold-start result or mobile/Windows/Apple package acceptance. The reported animation sample slice is post-transfer. No Rust-rendered application preview is released; existing Tauri package sizes above remain separate.

## Earlier Apple source scope

Those earlier local packages contain the same 36-file / 1,086,389-byte export.
Both DMGs pass read-only mounted inspection, executable CPU, exact-resource and
system-library checks. The unsigned iPhoneOS app passes static-link/import and
resource inspection. These are build/package measurements, separate from
installation, signing, physical-device runtime and store acceptance.

| Local source artifact | Bytes | Runtime scope |
| --- | ---: | --- |
| Intel macOS DMG | 4,498,823 | Relocated native window/quit verified; full UI automation needs OS authorization |
| ARM64 macOS DMG | 4,407,432 | Target compilation and package inspection; ARM runtime unverified |
| Intel native executable | 14,068,024 | Excludes external system WebKit and resource folder |
| ARM64 native executable | 13,870,752 | Excludes external system WebKit and resource folder |
| Unsigned ARM64 iPhoneOS app, logical file bytes | 11,076,290 | Uninstalled device build; not an IPA or store candidate |
| ARM64 iPhoneOS executable | 9,988,712 | Statically linked Rust plus Apple system dependencies |

The iOS simulator uses the same source but a different CPU/platform binary.
Its three real native-control cases and prolonged checks do not establish
physical iPhone performance, GPU/energy cost or minimum-OS clearance.

The Apple source checkpoint shares one 36-file / 1,086,389-byte web export across the Intel macOS app and statically linked iOS simulator app. Exact-resource and system-library checks pass. Intel macOS also passes a relocated 1060×760 window/native-exit probe; iOS 26.5 x86_64 passes three actual native-control tests covering transfers, keyed management, foreground lifetime and partial-upload cancellation. No build-directory Rust dynamic library is required. [Apple build/test guidance](apple-preview.md) separates these results from physical devices, installed/signing/store acceptance, GUI frame times, memory and energy.

## 0.1.1 preview release packages

The [release guide](preview-0.1.1.md) records six successful main CI stages and
the separately successful iOS simulator run. These downloaded packages use the
36-file/1,086,393-byte tested export; earlier tables retain their own source and
release versions.

| Released package | Bytes |
| --- | ---: |
| Intel macOS DMG | 4,492,538 |
| ARM64 macOS DMG | 4,405,045 |
| Windows x86 setup | 2,875,234 |
| Windows x64 setup | 3,075,944 |
| Linux x64 AppImage | 82,942,456 |
| Linux x64 Debian package | 4,678,406 |
| Unsigned Android arm64 APK | 16,095,760 |

Both DMGs pass read-only mounted resource/identity/architecture/system-import
checks. Downloaded Intel app and CLI runtime checks pass; ARM installation and
runtime remain unverified. The unsigned APK is an inspection artifact. No
signed/installable iOS package or store clearance is included.

## 0.1.1 preview.4 packages and UI measurements

[Preview.4](preview-0.1.1-4.md) contains these final packages. Android uses
37 indexed resources / 1,121,744 bytes; both Apple apps use37 exported files /
1,121,740 bytes. These totals describe bundled web assets, not runtime memory.

| Package | Bytes | Verification scope |
| --- | ---: | --- |
| Signed Android ARM64 direct APK, build100006 | 16,704,896 | Signature/payload/identity/alignment; x86_64 sibling emulator runtime |
| Intel macOS DMG | 4,613,478 | Mounted package checks, relocated window and native quit |
| ARM64 macOS DMG | 4,519,769 | Compiled on Intel and mounted package checks; ARM execution pending |

The same-emulator comparison reduces theme-change p95 by about61%. Idle adds
zero new frames; scroll has no demonstrated gain or60fps clearance. See the
[performance guide](performance-testing.md) for workload and rendering limits.
Publisher signing/notarization, physical-device behavior and installed upgrades
remain separate from package size and simulator results.

## Python and repository language percentages

[Emulator UI performance checks](performance-testing.md) define reproducible
settings, scroll, idle and startup workloads on inspected Android packages.
Their frame and process observations complement functional validation; the
measurement environment and rendering pipeline remain part of every result.

Python supports product/configuration synchronization, key/icon generation, packaging, identity/runtime checks and tool tests. These files are development tools, not HTTP request handlers. Node builds the static Next assets. Tauri uses the resulting local assets with its platform webview.

GitHub's language percentages describe detected source-code volume. They do not measure executable composition, memory, CPU time or request latency. Moving a build helper from Python to Rust would not accelerate a download path that never executes that helper. Keep runtime profiling and archive contents as the evidence for performance/size decisions.
