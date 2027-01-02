# Slint native comparison

This optional Slint1.18.1 client uses the independent Rust service without a WebView2 dependency. Interface work is paused; [preview.4](../../docs/distribution/0.1.2-preview.4.md) remains a historical comparison. Current UI development prioritizes [egui alpha.1](../../docs/distribution/0.1.2-alpha.1.md). Neither framework has completed adoption gates.

## Packages and usage

Preview.4 supplies Android ARM64, Windows x86/x64 portable ZIPs, modern/Ubuntu18 Linux AppImages and Intel/Apple Silicon macOS application ZIPs. It has no iOS package and retains its original four-platform scope and Android development certificate. See its release guide for download names, checksums and exact verification.

Extract the complete desktop ZIP or make the matching AppImage executable. Use --appimage-extract-and-run when FUSE is unavailable. Choose a folder or files, set permissions and Start. File selections are read-only and exclude siblings. Connect through the displayed address or QR; alternative addresses have their own QR. Files prefer7100 and optional tools7200, with actual bound ports shown.

Home groups selection, permissions and sharing controls. Settings contains language, appearance, port, closing behavior and About. Tools provides revision-checked text and local QR; Stop clears shared text. Native status menus offer Open/Stop/Quit. Android uses NativeActivity/Skia, private storage-backed selection/input dialogs, retained foreground sharing, notification Open/Stop and Quick Settings Stop/setup. No disabled module appears as an available action.

## Preferences and security

Validated folder, permission, language, appearance, port and network drafts are saved atomically beneath the platform configuration directory and application ID. Access keys, live policy revisions, network addresses and transfer history are never saved. INOUT_NATIVE_PREFERENCES can select another file; an empty value disables persistence. Concurrent writes replace complete documents, with the last successful writer taking precedence.

All user-file operations remain behind host/storage contracts. Start revalidates selection grants; applicable APIs enforce authorization, independent permissions, containment and limits. Live permission updates affect new admissions while admitted work retains its starting policy. Stop owns cancellation and cleanup. HTTP does not encrypt files or keys.

## Build and verification

Build the Vite static export in apps/web before the locked native release build:

    cargo build --manifest-path apps/native-slint/Cargo.toml --release --locked

Use scripts/build_native_android.py with --client slint for an unsigned ARM64 candidate. Align and sign for the explicitly selected channel before distribution. Preserve source/export identity and build sequentially in resource-limited environments. Future releases require the complete Android/Windows/Linux/macOS Intel/Apple Silicon/iOS set; a Slint build does not supply an iOS adapter.

For a Windows startup/choice check without starting sharing:

    ./scripts/verify_native_slint_windows.ps1 -BinaryPath path/to/share-native-slint.exe -ExpectedTitle inout -ReportPath .local/verification/native-startup.json -VerifyChoices

Use a fresh report path to preserve previous evidence. Source tests, compilation, packaged execution, installation and signing are separate results. Historical build logs and detailed review records remain local; [framework evaluation](../../docs/native-gui.md) and [platforms](../../docs/platforms.md) summarize adoption limits.

## Runtime limits and licenses

Windows prefers FemtoVG and supports a software-renderer fallback. Linux requires applicable graphics/fonts, X11/Wayland and desktop dialog/clipboard services; StatusNotifier support depends on the shell. Modern and Ubuntu18 packages have distinct glibc baselines. macOS applications are unsigned/not notarized; ARM64 and older-system execution remain unverified. Android declares API26; physical ARM64, older Android, accessibility, storage revocation and power behavior require acceptance.

Preview.4 has Linux extraction-mode transfer, Intel macOS sharing/tray and Android ARM64-translation emulator evidence. Its Windows compilation/package checks do not establish exact packaged runtime. Different source builds and older CI packages retain their original verification scope. Screenshots and package sizes do not establish input performance or energy behavior.

Source is MIT. Preserve LICENSE, [third-party notices](THIRD_PARTY.md), [public-resource notices](../../LICENSES/public-assets.md) and the [Slint distribution license](LICENSES/Slint-Royalty-free-2.0.md). Store delivery, F-Droid reproducibility, signed upgrades and physical-device acceptance remain separate gates.
