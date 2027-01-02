# Platforms and packages

## Release policy

Every new release, including previews/framework trials, must contain Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS application packages in the same release. Missing platforms block publication. Older-release links, CLI archives and build evidence are not substitutes. Historical partial trials keep their original status.

Windows requires separate x86/x64 portable applications, Linux an AppImage, Android arm64-v8a, macOS Intel/Apple Silicon packages or an inspected universal app, and iOS an ARM64 device IPA, unsigned with explicit self-signing installation instructions. See [release checklist](distribution/release-policy.md).

## Available editions

[Alpha.1](distribution/0.1.2-alpha.1.md) provides Android ARM64, Windows x86/x64, modern/Ubuntu18 Linux AppImages, Intel/Apple Silicon macOS apps and an unsigned iOS ARM64 IPA for self-signing. iOS uses the transitional foreground/private-storage client; simulator tests passed, physical installation/signing remain unverified.

Alpha.1's Android attachment is re-signed with the verified FileInfra certificate. Its preview package ID and version code are unchanged; earlier Debug-signed installations require backup and uninstall before installing it. Signature/alignment checks do not establish physical installation or upgrade acceptance.

[Release history](releases.md) lists the stable service and retained native previews. GitHub release pages separate application downloads, CLI archives and unsigned iOS developer artifacts; their CI note does not substitute for target-device verification.

| Edition | Android | Windows | Linux | macOS |
| --- | --- | --- | --- | --- |
| [Slint preview.4](distribution/0.1.2-preview.4.md) | ARM64 development-signed APK | x86/x64 portable ZIP | Modern/Ubuntu18 x64 AppImage | x64/ARM64 application ZIP |
| [egui preview.6](distribution/0.1.2-preview.6.md) | ARM64 development-signed APK | x86/x64 portable ZIP | Modern/Ubuntu18 x64 AppImage | x64/ARM64 application ZIP |
| [Tauri preview.1](distribution/0.1.2-preview.md) | ARM64 development-signed APK | x86/x64 portable ZIP | x64 AppImage/DEB | x64/ARM64 DMG |
| [Slint preview.2](distribution/0.1.2-preview.2.md) | Absent | x86/x64 native ZIP | Ubuntu18 x64 trial AppImage | Absent |
| [egui preview.3](distribution/0.1.2-preview.3.md) | Absent | x86/x64 native ZIP | Modern x64 ZIP; no AppImage | x64/ARM64 application ZIP |

Preview.2 and preview.3 are historical partial evaluations and do not meet the new release policy. The latest stable release remains [0.1.1](distribution/0.1.1.md).

## Runtime requirements

| Target | Requirement/limit |
| --- | --- |
| Windows Tauri | Installed WebView2; portable ZIP does not bundle an offline browser engine. |
| Windows Slint | No WebView2; software renderer fallback when suitable OpenGL is absent. |
| Windows egui | No WebView2; Glow requires working OpenGL, with no Slint software fallback. |
| Modern Linux Tauri/egui | Current artifacts reference GLIBC2.39; graphics and desktop libraries also apply. |
| Ubuntu18 Slint | GLIBC2.27, fonts, X11/Wayland, xkbcommon and OpenGL/Mesa; portal/backend for picker. Extraction mode can avoid FUSE. |
| macOS | Architecture-specific packages; unsigned/not notarized. egui declares11.0 but execution there is unverified. |
| Android Tauri | API24 declared; ARM64 development signature. Minimum WebView, storage and device lifecycle acceptance are separate. |

HTTP is unencrypted. Machine execution/firewall policies still apply. No package guarantees every historical OS.

## Verified scope

- Tauri preview.1: multi-platform compilation/package checks; Intel macOS launch/quit and a3GiB Linux transfer/integrity/range probe. Android physical notification/tile/grant/power gates remain open.
- Slint preview.2: Windows MSVC cross-compilation/PE/ZIP checks; exact Ubuntu18 AppImage Start/upload/download/confirmed Stop in Xvfb/Mesa extraction mode. Physical desktop/FUSE/Wayland/input remain open.
- egui preview.3: Windows MSVC/PE checks; modern Linux Xvfb/Mesa Start/transfers/live permissions/Stop/close; Intel macOS window launch/quit. macOS sharing attempt stayed pending; ARM64 execution is unverified.

Exact Windows runtime, restricted accounts, physical input/accessibility, installation/upgrade and signing are not established by cross-compilation. Release notes record concise verification scope; detailed build metadata remains local.

## Platform work remaining

Published egui preview.6 x86/x64 binaries reproduce TaskDialogIndirect loader failure (0xC0000139) on Windows 10 22H2 build19045.6466. Rebuilt binaries with an embedded Common Controls v6 manifest clear that loader failure on both architectures. The same VM's Microsoft Basic Display Adapter then fails the OpenGL 2.0+ check, so GUI startup, transfers and normal close remain unverified there. Alpha.1 includes this manifest fix, inspected in both portable packages. Exact alpha.1 GUI execution remains unverified.

1. Complete physical-device/storage/input/accessibility acceptance for both native Android clients. Both ARM64 APKs run in API 36 with ARM64 translation; this does not establish physical ARM64 or old Android acceptance.
2. Validate macOS ARM64 and older macOS. Current Intel egui isolated-root Start/upload/download/range, background sharing, tray Open/Stop and confirmed Stop pass; this does not validate old preview.3 artifacts.
3. Validate exact Windows portable packages, software/basic graphics, IME and restricted accounts.
4. Validate FUSE/Wayland and representative physical Linux desktops; both native clients now have modern and Ubuntu 18.04 AppImages.
5. Complete signing/upgrade/device gates before framework adoption.

[iOS](distribution/apple-preview.md) is required for future publication. Alpha.1 provides a transitional foreground/private-storage ARM64 IPA with Sideloadly/AltStore self-signing instructions. Three simulator tests and package inspection passed; physical installation, local networking and publisher signing remain unverified. Egui has no iOS adapter/package. Historical releases retain their original scope. [CLI](../README.md) suits headless/script use and does not replace an application package.

The current egui Intel macOS development build validates isolated-root sharing, upload/download/range, background retention, native tray Open/Stop and confirmed cleanup. Older macOS, ARM64 execution and installation/signing remain separate.

Native Android directory/file selection now delegates to the private storage browser. Quick Settings Stop/setup and storage revocation have emulator evidence; physical-device acceptance remains separate.

The native preview AppImages passed Start/upload/full download/suffix Range/collision checks in Xvfb/Mesa extraction containers. Legacy packages require GLIBC 2.27; modern packages require GLIBC 2.39. Both Intel native clients passed isolated-root transfers and native status controls. Windows execution, macOS ARM64/older systems, signing and physical devices remain open.

Egui preview.6 applies Apple-oriented layout across desktop and Android. The final UI has geometry/input tests and emulator/Intel macOS/Linux extraction evidence. Android Back/reopen uses retained native state and repeated cycles pass; a prior black-window/ANR regression was corrected. Windows target execution, physical Android, macOS ARM64/old systems and signing acceptance remain open.

Alpha.1 passed thirteen native UI tests and eleven packaging tests locally. Windows x64 CI passed tests, strict Clippy, compilation and PE inspection. All required architectures compiled and packaged; Android signature/alignment passed after certificate migration. Targeted browser regression covers file operations, drafts, navigation/history and phone layouts. These checks do not establish installation, physical-device or all-platform runtime acceptance.

Alpha.1 includes nearby desktop sharing actions, visible folder shortcuts, Fluent switches, short optional transitions and rounded runtime branding. Target-device acceptance remains separate. Android certificate migration is explicit; desktop publisher signing/notarization and iOS physical installation remain open.
