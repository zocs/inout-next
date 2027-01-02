# Product

## Purpose

inout lets a device share files with another device's browser over a local network. Users select a directory, choose permissions, start the service and share an address or QR code.

## Experience

Keep selection, Start/Stop, permissions and the primary connection visible. Fold alternative addresses and advanced options. Settings holds language, appearance, supported background behavior and About. Starting remains explicit after application recreation.

The browser offers downloads, optional uploads/management and bounded previews. Deletion requires a key. Errors and uncertain outcomes offer recovery. HTTP authorization does not encrypt transfers.

## Implementation and coverage

Use independent Rust domain/storage/HTTP/host contracts and a static React manager. Tauri supplies transitional desktop/Android delivery. Slint and egui are evaluations, with no adopted replacement renderer.

The current native release is [0.1.2-alpha.1](docs/distribution/0.1.2-alpha.1.md), using egui on desktop/Android and a transitional foreground iOS host. Every new release must supply Android, Windows x86/x64, Linux AppImage, macOS Intel/Apple Silicon and iOS ARM64 application packages in the same release. Unsigned iOS IPAs require self-signing instructions. Partial trials remain historical; runtime/signing limits stay explicit. See [requirements](docs/requirements.md), [platforms](docs/platforms.md) and [roadmap](ROADMAP.md).
