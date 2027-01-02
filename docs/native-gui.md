# Native framework evaluation

## Goal

Evaluate Rust native clients using the same service/storage contracts. Current UI work prioritizes egui/eframe under Apple Human Interface Guidelines; Slint interface work is paused and preview.4 remains a comparison. Neither is adopted. Tauri remains transitional.

## Current candidates

| Candidate | Implementation | Limits |
| --- | --- | --- |
| Slint1.18.1 | Native file/folder/QR/permissions, tools text, private records, preferences, diagnostics and ARM64 Android adapter | Four-platform preview.4; physical-device, Windows runtime and macOS ARM64/older-system gates open |
| egui/eframe0.38.1 | Glow Apple-oriented Share/Activity/Settings, file/folder selection, permissions/QR, tools, activity and persisted English/Chinese preferences; ARM64 Android adapter | Android native dialogs for key/text input; physical-device gates and desktop runtime gates open; no software renderer fallback |
| Tauri | Released desktop/Android workflow and platform adapters | WebView dependencies; Windows offline runtime issue |

Native trials embed browser resources, not a browser engine. Their different features/fonts/renderers make package size alone an invalid performance comparison.

## Adoption gates

1. Usable Android, Windows, Linux, macOS and iOS adapters, with both macOS architectures and the required packages. Transitional iOS distribution does not establish egui iOS adoption.
2. Correct storage grants, lifecycle, permissions, publication and cleanup.
3. Target keyboard/IME/screen-reader/focus/font/graphics validation.
4. Dependency licensing, runtime compatibility, installation/signing continuity.
5. Matched frame/input latency, idle/RSS and energy measurements.

Desktop compilation does not supply Android storage/lifecycle/input. The egui ARM64 Android candidate runs on an API36 emulator with ARM64 translation; native dialog text publication, background sharing and notification Stop were exercised. This does not establish physical ARM64-device or old-Android acceptance. Exact Windows runtime, older macOS and ARM64 execution remain open; see [platforms](platforms.md).

## Comparison workflow

Use the same directory selection, Start/Stop, address/QR and permissions scenario. Then compare platform styling, feature coverage, package/offline dependencies and performance. Keep full evidence local and publish concise measured facts. Missing tests are open gates, not proof that a framework fails.

Iced, GPUI, Floem, Freya and Relm4 are additional research candidates. None has a validated application here.

## Build and distribution

Build the static manager before native release targets. See [Slint](../apps/native-slint/README.md), [egui](../apps/native-egui/README.md), [release policy](distribution/release-policy.md) and [design](../DESIGN.md). Future releases require Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS device application packages. Alpha.1 supplies the complete package set, including a transitional unsigned iOS IPA with self-signing instructions. Egui iOS adaptation, publisher signing and physical installation remain open. Android alpha.1 uses FileInfra’s certificate; earlier Debug-signed installations require backup/uninstall.

Both branches implement native status menus. Egui alpha.1 offers Ask/Background/Exit on closing with optional persistence; its toolbar has no background button. Intel egui tray Open/Stop and isolated-root transfers run successfully; Linux StatusNotifier host support and physical Windows/macOS ARM64 checks remain required.
