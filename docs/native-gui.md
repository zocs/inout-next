# Native framework evaluation

The Slint development branch adds a native ARM64 Android adapter: bottom navigation, system directory/file selection, text tools and a retained foreground host with Open/Stop notifications. No new four-platform release is published; physical-device, desktop tray and full platform acceptance remain open.

## Goal

Develop Slint as the selected primary client and continue egui/eframe as a separate preview comparison. Both use the same service/storage contracts, Tauri layout reference and FileInfra functional baseline. Production adoption still requires platform gates; Tauri remains transitional.

## Current candidates

| Candidate | Implementation | Limits |
| --- | --- | --- |
| Slint1.18.1 | Native folder/QR/permissions, live Apply, preferences, diagnostics and key clipboard protection | Partial desktop packages; mobile/device adoption gates open |
| egui/eframe0.38.1 | Glow Home/Settings, folder/permissions/QR, live Apply and confirmation | English/session-only, no Android adapter, no Slint software fallback |
| Tauri | Released desktop/Android workflow and platform adapters | WebView dependencies; Windows offline runtime issue |

Native trials embed browser resources, not a browser engine. Their different features/fonts/renderers make package size alone an invalid performance comparison.

## Adoption gates

1. Usable Android, Windows, Linux and macOS application adapters and required release packages.
2. Correct storage grants, lifecycle, permissions, publication and cleanup.
3. Target keyboard/IME/screen-reader/focus/font/graphics validation.
4. Dependency licensing, runtime compatibility, installation/signing continuity.
5. Matched frame/input latency, idle/RSS and energy measurements.

Desktop compilation does not supply Android storage/lifecycle/input. egui Android integration is absent. Exact Windows runtime, older macOS and ARM64 execution remain open; see [platforms](platforms.md).

## Comparison workflow

Use the same directory selection, Start/Stop, address/QR and permissions scenario. Then compare platform styling, feature coverage, package/offline dependencies and performance. Keep full evidence local and publish concise measured facts. Missing tests are open gates, not proof that a framework fails.

Iced, GPUI, Floem, Freya and Relm4 are additional research candidates. None has a validated application here.

## Build and distribution

Build the static manager before native release targets. See [Slint](../apps/native-slint/README.md), [egui](../apps/native-egui/README.md), [release policy](distribution/release-policy.md) and [design](../DESIGN.md). All new releases require the complete four-platform application set.

Both branches implement native status menus and persisted closing-to-background. Intel egui tray Open/Stop and isolated-root transfers run successfully; Linux StatusNotifier host support and physical Windows/macOS ARM64 checks remain required.
