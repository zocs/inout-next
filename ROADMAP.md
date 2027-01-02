# Roadmap

## Release gate

Every future release must provide Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS application packages in the same release. Windows requires x86/x64 portable, Linux AppImage, Android arm64-v8a, macOS both declared architectures or an inspected universal app, and iOS ARM64 device IPA with self-signing instructions when unsigned. Missing packages block publication; historical releases retain their original scope.

## Current implementation

The independent Rust service and static React manager support permissions, streaming, safe publication, bounded previews and optional tools. Tauri supplies transitional desktop/Android delivery. Slint and egui are optional native evaluations with different feature coverage.

[Alpha.1](docs/distribution/0.1.2-alpha.1.md) includes nearby desktop sharing actions, labelled folder shortcuts, Fluent switches, optional transitions, rounded runtime branding and About attribution. Browser drafts/navigation persist across page changes; failed native settings saves offer recovery. The complete package set includes a transitional unsigned iOS IPA. Android is re-signed with FileInfra’s certificate; migration and device limits remain explicit.

## Next priorities

Implement an egui iOS adapter and validate physical installation, networking, input and accessibility. Preserve the transitional foreground/private-storage IPA and both macOS architectures. Alpha.1’s three simulator tests and ARM64 IPA inspection do not establish physical-device or publisher-signing acceptance.

Alpha.1 ships the Windows Common Controls v6 manifest fix. Validate its exact portable packages on representative OpenGL 2.0+ hardware. A Windows 10 VM confirms the historical loader failure and its removal, while its basic display adapter remains a renderer acceptance blocker.

Native functionality must meet the FileInfra baseline: notification/tray status and controls, tools workspace, first-launch Downloads, system shortcuts, checked directory grants, and access/transfer records. Tauri remains the layout/feature reference while egui with Apple Human Interface Guidelines is the current UI focus; Slint interface work is paused after preview.4.

1. **Native platform acceptance:** physical Android storage/input/accessibility/power checks, exact Windows runtime, Linux FUSE/Wayland and macOS ARM64/older-system execution. Alpha.1 supplies the complete distribution set; egui iOS adaptation and device acceptance remain adoption gates.
2. **Consistent application workflow:** directory/file selection, Home/Settings, per-address QR, permissions, tools, tray/notification controls and bounded records across supported clients.
3. **Compatibility:** restricted Windows offline use, basic graphics, old-glibc Linux packages, Android minimum/current OS and signing continuity.
4. **Transfer reliability:** real two-device70+GiB endurance, interruption recovery and durable resume/history contracts.
5. **Accessibility/performance:** Chinese IME, keyboard/screen readers, fonts, frames/input latency, RSS and energy on matched devices.

## Framework decision

Prioritize egui/eframe UI refinement and compare the retained Slint preview using the same host/storage contracts and core workflow. Neither has completed production/platform acceptance. Package sizes/screenshots/cross-compilation alone do not determine a winner. Iced and other candidates remain research options, not validated replacements.

## Later capabilities

SAF/scoped/alternate providers; network events/hotspots; durable native history and safe-open; archive/editor/search modules. Disabled modules must have no active API/action.

## Distribution

Use alpha/beta/rc for future version channels, preserve historical tags and package scope, and keep stable downloads prominent. Full packaging CI is manual after local verification and batched commits; release notes identify actual verification rather than imply a green all-platform CI run.

Keep exact source/export/resources matched, stable identity/signatures preserved and build-cache retention bounded. Complete [release policy](docs/distribution/release-policy.md), [platform gates](docs/platforms.md), [signing](docs/distribution/signing.md) and [store readiness](docs/distribution/store-readiness.md). Store delivery is separate from direct download packages.

Validate the refined desktop action/QR transition and directory shortcuts with physical keyboard, screen reader and graphics drivers. Keep reduced-motion behavior and mobile fixed actions in the platform acceptance scope.
