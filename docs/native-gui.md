# Native GUI evaluation

Android, Windows, Linux and macOS are mandatory minimum targets. The egui macOS x64/arm64 packages complete desktop compilation coverage, not four-platform adoption: egui Android storage/lifecycle/input/application integration remains open. Intel macOS window launch is verified; ARM64 execution and physical input/accessibility remain separate.

The [egui/eframe comparison](distribution/0.1.2-preview.3.md) now implements a focused Fluent desktop prototype using the same host service. Glow, English/session-only setup, core directory/permissions/QR/confirmation workflow and target validation remain distinct from the broader Slint trial. Neither toolkit is adopted; no matched performance winner is claimed.

The [0.1.1 regular release](distribution/0.1.1.md) keeps Tauri as the transitional desktop/mobile host and Vite + React as the static HTTP manager. Slint is the first opt-in evaluation; egui/eframe is an active Fluent desktop comparison candidate. No replacement renderer has been adopted. [Preview.2](distribution/0.1.2-preview.2.md) supplies lightweight Slint Windows x86/x64 and Ubuntu 18.04 AppImage trials without WebView2.

## Functional Slint desktop trial

The trial controls the real renderer-free share-host service without a WebView. It includes native themes/languages, folder shortcuts and selection, labelled endpoints and URL-only QR, independent permission drafts/live Apply, current-run receipts, diagnostics and confirmed interruption. The two-worker Tokio bridge bounds commands and coalesces passive progress while retaining completion identity.

Release GUI builds require and embed the static browser export. Validated preferences exclude keys and live revisions. Clipboard handling protects masked/shown key Copy/Cut/PRIMARY without disabling ordinary selection, paste or composition. Windows has a software renderer fallback when OpenGL is unavailable.

The integration's Linux locked tests and strict Clippy cover real TCP/provider behavior and production-AppWindow testing-backend geometry/input. Such tests do not establish physical fonts, display presentation, assistive input, installation or device performance. Historical five-target CI and Windows trial packages predate this integration and retain their own scope.

## Required adoption gates

| Gate | Required evidence |
| --- | --- |
| Desktop targets | Linux/macOS/Windows build, real launch/input, installation/upgrades and runtime dependencies |
| Windows32 | Real32-bit OS, software rendering, keyboard/IME/accessibility and package execution |
| Android | Explicit minimum API/toolkit decision, grant/provider adaptation, Chinese input/TalkBack, physical ARM64/16KiB and lifecycle/energy |
| iOS/iPadOS | Native host, scoped documents, foreground interruption, Chinese input/VoiceOver, signed physical execution and store requirements |
| Accessibility | Actual screen reader, keyboard, focus, contrast and reduced-motion behavior |
| Distribution | SDK/dependency licensing, retained notices, channel identities/signing and reproducible packaging |
| Performance | Matched presented frames, input latency, idle/RSS, resource/relocated-package and energy measurements on target devices |

Actively compare egui with Slint under the same platform, accessibility/distribution and performance gates. An untested platform is an open gate, not proof of failure. Iced remains a comparison option. The existing API24 Tauri goal does not establish a native Slint or egui Android minimum-runtime pass.

## Windows default renderer and input

Retain the software fallback, native locale/theme value actions and secret-input privacy behavior. Fixed backend tests and historical Windows execution are separate from physical standard selection/IME/assistive input, real32-bit installation/offline operation and current presented-frame acceptance.

## Build and verify

Build the web export first, then run cargo test/build with the apps/native-slint/Cargo.toml manifest. A renderer-free build uses --no-default-features; GUI builds use the default gui feature. Resource embedding and final package checks must use the same export.

The trial's [README](../apps/native-slint/README.md), [third-party notices](../apps/native-slint/THIRD_PARTY.md) and retained Slint license govern its packaging. It does not alter stable Tauri installation identity. See [platform readiness](platforms.md), [technology direction](../ROADMAP.md#technology-direction), [architecture](architecture.md) and [design](../DESIGN.md). Full comparison/review/validation records remain local.

## Additional Rust candidates

Keep Slint-first evaluation and actively compare egui/eframe. Other candidates
for a focused prototype are [iced](https://github.com/iced-rs/iced) (retained
state/update architecture and custom desktop controls), [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui)
(GPU-oriented desktop application toolkit, requiring platform/accessibility
assessment), [Floem](https://github.com/lapce/floem) (reactive desktop views),
[Freya](https://github.com/marc2332/freya) (Skia-backed Rust UI with Dioxus-style
components), and [Relm4](https://github.com/Relm4/Relm4) (GTK4, strongest fit for a
Linux-oriented app). Each needs real target, input, accessibility and distribution
checks before adoption; none is validated as a replacement here. A framework
change alone does not supply platform navigation, trays, grants or mature UX.
