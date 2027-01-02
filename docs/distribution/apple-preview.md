# Apple applications

## Packages

[0.1.2-alpha.1](0.1.2-alpha.1.md) includes Intel and Apple Silicon macOS application ZIPs and an unsigned ARM64 iOS IPA. Three iOS simulator integration tests pass; physical signing/installation remain unverified.

| Edition | macOS | iOS |
| --- | --- | --- |
| [Alpha.1](0.1.2-alpha.1.md) | Intel/Apple Silicon application ZIP | Unsigned ARM64 IPA; self-signing required |
| [Tauri preview.1](0.1.2-preview.md) | Intel/Apple Silicon DMG | Unsigned ARM64 app ZIP; build evidence |
| [egui preview.3](0.1.2-preview.3.md) | Intel/Apple Silicon application ZIP | Absent |

macOS trial packages are not notarized. Future releases require both Intel and Apple Silicon macOS applications (or an inspected universal app) and an iOS ARM64 device IPA, unsigned with explicit self-signing installation instructions. Simulator apps do not meet the device-package gate. An unsigned ARM64 IPA is accepted with self-signing instructions. Egui has no iOS adapter; the transitional iOS host supplies the device IPA with distinct foreground/private-storage scope. Historical releases retain their original scope.

## macOS usage

Open the application matching your architecture. egui ZIPs contain Inout Next.app; keep trials separate from installed Tauri editions sharing the stable identity. Select a directory and start sharing explicitly.

Intel egui source builds have isolated-root sharing, transfer/range and native status-control evidence on a modern Mac. Historical preview.3 had only window launch/quit evidence. ARM64 compilation/inspection is not Apple Silicon execution. A declared minimum11.0 does not establish runtime acceptance there.

## iOS lifecycle

The Tauri iOS host shares private storage in the foreground. Leaving the foreground stops sharing; returning requires explicit Start. Scoped document selection, background service ownership and signed physical delivery are not supplied by the unsigned build.

## Validation and distribution

Complete initial validation locally and accumulate a coherent batch of commits before pushing. Limited CI should address specific target gaps; simulator tests do not produce an ARM64 device IPA. Before launching an iOS simulator, inspect available RAM, memory pressure, swap and existing VM/build workloads on both local Mac and build host. Recheck immediately before launch, keep one simulator/build workload active and defer when headroom is insufficient or pressure is rising. Do not stop unrelated workloads without authorization.

Native builds use the existing Mac/Xcode SDK when no Docker cross-toolchain is available; no VM is required. Separate compilation, package/resource/architecture inspection, actual interaction, installation, signing/notarization and stores.

Keep product display data separate from stable native identity. Preserve signing continuity rather than creating new keys during renderer evaluation. See [platforms](../platforms.md), [signing](signing.md) and [release policy](release-policy.md).

Historical Apple preview results belong to their original release guides, not current platform acceptance.

## Unsigned IPA installation

An unsigned ARM64 IPA may be distributed for self-signing with [Sideloadly](https://sideloadly.io/) or [AltStore](https://altstore.io/). It cannot be installed directly. Use your own Apple ID and a tool compatible with your device/iOS version; signing validity, renewal and account/device restrictions apply. Simulator testing does not establish physical-device installation or runtime acceptance. The iOS client remains the transitional foreground/private-storage host, separate from egui.
