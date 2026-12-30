# Platform readiness

The minimum platform scope is Android/Windows/Linux/macOS. egui macOS Intel and Apple Silicon builds are supplied separately in preview.3, with system-framework linkage and unsigned application bundles. Intel window launch is verified on a modern Mac; ARM64 is compilation-only. No macOS11 installation, signing/notarization or egui Android acceptance is claimed. Android remains the Tauri ARM64 preview.

[Preview.3](distribution/0.1.2-preview.3.md) provides egui Windows x86/x64 and modern Linux x64 trials. Linux Xvfb/Mesa interaction and Windows MSVC compilation/PE inspection are separate scopes; Windows execution remains open. Glow requires OpenGL and has no Slint software fallback. The egui Linux build is not an Ubuntu18 compatibility claim.

## Lightweight native compatibility preview

[Preview.2](distribution/0.1.2-preview.2.md) adds Slint Windows x86/x64 ZIPs without WebView2 (7.47/7.57 MiB) and a separate Ubuntu 18.04/glibc 2.27 AppImage (10.33 MiB). The packaged legacy AppImage passes actual Start, upload/download and confirmed Stop with Xvfb/Mesa in Ubuntu 18.04 using extraction mode; this is container execution, not physical-desktop/FUSE validation. Windows cross-compilation and PE inspection pass; Windows startup, restricted-account, graphics/input and signing validation remain open. The modern Tauri AppImage requires GLIBC_2.39 and stays available in preview.1. Its Windows portable still needs installed WebView2. No full fixed-runtime browser bundle is shipped.

## 0.1.2 preview scope

Windows adds a desktop portable ZIP containing share-desktop.exe, exact web resources and notices, with no installer. It requires an existing WebView2 Runtime; static CRT does not remove that dependency or bypass machine policy. Linux AppImage continues to use the Tauri/WebKitGTK host. Build-host work uses resource-limited Docker containers; Windows MSVC cross-compilation is not Windows execution.

Android system Downloads/DCIM shortcuts, updated notifications and Quick Settings tile require target validation. The tile can stop active sharing and restart last confirmed in-process settings; a cold process opens the app. iOS remains foreground/private-storage-only and exposes no unsupported folder or background controls. Slint remains optional, with a first-launch Downloads fallback; it is not adopted as the release interface.

[0.1.1](distribution/0.1.1.md) is the first regular Rust service/static manager release. Tauri remains the transitional host and Slint an opt-in trial. Compilation, actual execution, installation/upgrades, signing and stores are distinct.

| Platform | Release direction | Separate gates |
| --- | --- | --- |
| macOS Intel | Portable server and transitional Tauri application | Full current GUI, installed upgrades, signing/notarization |
| macOS Apple Silicon | Build target and earlier preview packages | Current execution, signing and device/input validation |
| Linux x64 | Portable server, modern Tauri DEB/AppImage | GUI/install and distribution-specific libraries |
| Ubuntu18.04/glibc2.27 | Portable server built/run in the matching environment | Default18.04 lacks WebKitGTK4.1 for Tauri desktop |
| Windows x64 | Portable server and transitional NSIS | Full current GUI, install/uninstall/upgrade, signing/offline WebView2 |
| Windows x86 | Supported compilation target and historical preview | Current package checks and real32-bit OS/runtime |
| Android ARM64/API24+ | Explicit preview channel, external grants and owned service | Physical ARM64/16KiB/minimum OS, Android10 external runtime, power policies and signing continuity |
| iOS/iPadOS | Unsigned ARM64 composition and simulator tests | Signed physical installation, minimum runtime, scoped documents/IPv6/VoiceOver/TestFlight |
| Slint desktop | Optional Linux/Windows/macOS evaluation target | Renderer adoption, physical input/accessibility/font/frame/energy and distribution gates |

## 0.1.2 source verification

157 Rust workspace cases,21 Tauri cases and strict core/Tauri Clippy pass.
33 renderer-free Slint cases,86 Python tooling cases and215 browser cases pass.
The final preview/palette follow-up15 cases also pass. Mac Intel launch/resource/
quit, Apple Silicon target compilation and unsigned iOS ARM64 compilation have
independent scope; Windows x86/x64 cross-compilation is not Windows execution.
See[0.1.2 preview](distribution/0.1.2-preview.md) for final package/target scope.

## 0.1.1 validation

The merged source passes 149 macOS Rust workspace tests, 19 Tauri tests, strict core/Tauri Clippy, Web typecheck/prerender/build, 85 Python tests and 205 browser cases. Linux workspace/Slint tests and strict Clippy pass. Latest Windows applicable host/Tauri cases pass 13/19. Browser cases use the real Rust service with explicitly simulated native IPC fixtures. All ten delivered packages contain the exact seven-file/403,602-byte export. Android API 36 x86 emulator external-folder sharing and three iOS 26.5 simulator controls pass. The release guide records runtime and package scope; earlier preview/CI results retain their historical scope.

## Mobile lifecycle

Android grants external access only after user selection and rechecks before Start. Private storage remains available without external grants. Its foreground service retains the session across Home/Activity recreation; Stop, task removal, process death and timeouts can end sharing. An old API26 Chromium69 WebView cannot run the current browser UI. API24 declaration alone does not establish minimum-device acceptance.

iOS shares private storage while foreground only. Home/interruption stops the listener and return requires manual Start. Unsigned device compilation, simulator controls and signed physical execution are distinct. No store clearance follows from compilation.

## Distribution and compatibility

Keep exact source, exported resources, package architecture and native identity matched. Modern Linux packages retain measured GLIBC/WebKitGTK requirements; portable Ubuntu18 service support does not establish desktop GUI compatibility. Windows needs WebView2 with an explicit offline distribution strategy. Direct macOS packages remain separate from Mac App Store sandbox/signing profiles.

Retain channel application IDs, monotonic native build numbers and signing certificates across upgrades. Development-signed preview Android packages do not upgrade the earlier canonical direct app. See [release guide](distribution/0.1.1.md), [signing](distribution/signing.md), [privacy](distribution/privacy-data-inventory.md), [store gates](distribution/store-readiness.md) and [native evaluation](native-gui.md).

## CI

The verification workflow runs source, browser, packaging and target checks in a serial repository-wide queue. Historical CI links in renderer/distribution guides establish only those named checkpoints. Current local target/runtime and package evidence is recorded separately in the 0.1.1 release guide; no uncompleted runner or device check is labelled successful.

## Preview.1 delivery

The[0.1.2 preview](distribution/0.1.2-preview.md#preview1-packages) supplies separate
Windows x86/x64 desktop portable ZIPs, Linux x64 AppImage/DEB, Android arm64-v8a
preview APK, macOS Intel/Apple Silicon DMGs, unsigned iOS ARM64 app ZIP and portable
servers. Exact resources, identities and architecture are checked. Android's
preview signer is unchanged from0.1.1. No cross-compilation result is treated as
Windows/Apple Silicon/physical Android execution or installed-upgrade clearance.

Linux's final3GiB integrity/range/clean-stop probe passes with about2.4MiB RSS
increase. Windows PE imports confirm static CRT for both architectures. Package
resources match exactly; physical/mobile/desktop installation gates above remain.
