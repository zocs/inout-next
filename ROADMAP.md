# Roadmap

The Slint development branch adds a native ARM64 Android adapter: bottom navigation, system directory/file selection, text tools and a retained foreground host with Open/Stop notifications. No new four-platform release is published; physical-device, desktop tray and full platform acceptance remain open.

## Release gate

Every future release must provide Android, Windows, Linux and macOS application packages in the same release. Windows requires x86/x64 portable, Linux AppImage, Android arm64-v8a, and macOS declared architectures. Missing platforms block publication; historical partial framework trials are not templates for future releases.

## Current implementation

The independent Rust service and static React manager support permissions, streaming, safe publication, bounded previews and optional tools. Tauri supplies transitional desktop/Android delivery. Slint and egui are optional native evaluations with different feature coverage.

## Next priorities

Native functionality must meet the FileInfra baseline: notification/tray status and controls, tools workspace, first-launch Downloads, system shortcuts, checked directory grants, and access/transfer records. Tauri remains the layout/feature reference while Slint is the selected direction and egui Android is developed as a comparison.

1. **Native platform acceptance:** physical Android storage/input/accessibility/power checks, exact Windows runtime, Linux FUSE/Wayland and macOS ARM64/older-system execution. Both preview branches now package all four required platforms.
2. **Consistent application workflow:** directory/file selection, Home/Settings, per-address QR, permissions, tools, tray/notification controls and bounded records across supported clients.
3. **Compatibility:** restricted Windows offline use, basic graphics, old-glibc Linux packages, Android minimum/current OS and signing continuity.
4. **Transfer reliability:** real two-device70+GiB endurance, interruption recovery and durable resume/history contracts.
5. **Accessibility/performance:** Chinese IME, keyboard/screen readers, fonts, frames/input latency, RSS and energy on matched devices.

## Framework decision

Evaluate Slint first and actively compare egui/eframe using the same host/storage contracts and core workflow. Neither is adopted. Package sizes/screenshots/cross-compilation alone do not determine a winner. Iced and other candidates remain research options, not validated replacements.

## Later capabilities

SAF/scoped/alternate providers; network events/hotspots; durable native history and safe-open; archive/editor/search modules. Disabled modules must have no active API/action.

## Distribution

Keep exact source/export/resources matched, stable identity/signatures preserved and build-cache retention bounded. Complete [release policy](docs/distribution/release-policy.md), [platform gates](docs/platforms.md), [signing](docs/distribution/signing.md) and [store readiness](docs/distribution/store-readiness.md). Store delivery is separate from direct download packages.
