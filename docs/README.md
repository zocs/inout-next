# Documentation index

Status updated: **2026-12-28**. The current public release is experimental
[0.1.1-preview.6](https://github.com/zocs/inout-next/releases/tag/v0.1.1-preview.6).
The implementation remains Rust service + static Next.js UI + transitional
Tauri hosts. A Rust-rendered replacement GUI has not been adopted or released.

## Product and contracts

- [English README](../README.md) · [中文说明](../README_zh.md) · [Product context](../PRODUCT.md)
- [Requirements](requirements.md) · [Roadmap](../ROADMAP.md) · [Changelog](../CHANGELOG.md)
- [Architecture](architecture.md) · [Module contracts](modules.md) · [HTTP/native API v1](../contracts/api-v1.md)
- [Branding and stable identity](branding.md) · [Design and UI references](../DESIGN.md)
- [Network/QR behavior and planned recommendations](network-selection.md)
- [Native GUI evaluation](native-gui.md) · [原生 GUI 评估](native-gui_zh.md)

## Distribution and validation

- [Current release assets and measured results](distribution/preview-0.1.1-6.md)
- [Platform matrix and limits](platforms.md)
- [Android service, connection actions and installation](distribution/android-background.md)
- [Apple builds and automatic tests](distribution/apple-preview.md)
- [Performance workloads and emulator measurements](distribution/performance-testing.md)
- [Package size and runtime requirements](distribution/size-and-runtime.md)
- [Signing, channels and certificate continuity](distribution/signing.md)
- [Store readiness](distribution/store-readiness.md) · [Privacy data inventory](distribution/privacy-data-inventory.md)

Earlier preview.4 includes the signed ARM64 Android direct APK/build100006 and two macOS
DMGs. Both Android x86_64 emulator channels pass functionality/background tests;
four ABI/channel APKs build and pass inspection. Browser coverage is140 cases,
tooling70 cases. iOS26.5/x86_64 builds, installs and passes3 native tests without
skips or expected failures. Intel Mac launches/quits; ARM Mac has target
compilation/package checks only. Six uploaded assets have verified sizes/SHA256.

Same-emulator theme-change p95 improves about61%; scrolling remains variable
and has no demonstrated gain or60fps pass. The default port is5050, with up to20
consecutive bind attempts on address-in-use. Android owned sessions survive
Home, but timeout/battery policy can end them; iOS remains foreground-only.

## Historical releases

These guides retain the behavior and measurements of their own packages.
Preview.6 supplies current Windows x64/Linux x64 packages; earlier attachments remain unchanged.

- [0.1.1-preview.3](distribution/preview-0.1.1-3.md): compact action/status refresh
- [0.1.1-preview.2](distribution/preview-0.1.1-2.md): Android background sharing
- [0.1.1-preview.1](distribution/preview-0.1.1.md): desktop distribution
- [0.1.0-preview.2](distribution/android-preview.md): Android foreground-only
- [0.1.0-preview.1](distribution/preview.md): original desktop distribution

## Remaining work

Priorities are repeatable scrolling profiles and targeted improvements, physical
Android upgrade/background/battery/minimum-OS/16KiB/two-device tests, and Apple
Silicon execution. SAF/import/local manager, Apple document grants, minimum iOS,
IPv6/VoiceOver, publisher signing/notarization/TestFlight and store acceptance
remain independent gates. No signed iOS device download is available. HTTP is
unencrypted; store security/disclosure work remains open.

Detailed handoff, review reports, experiments and validation evidence stay in
ignored local records. Public documentation contains product usage, contracts,
measured facts and limits.
