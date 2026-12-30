# Apple applications

## Packages

| Edition | macOS | iOS |
| --- | --- | --- |
| [Tauri preview.1](0.1.2-preview.md) | Intel/Apple Silicon DMG | Unsigned ARM64 app ZIP; build evidence |
| [egui preview.3](0.1.2-preview.3.md) | Intel/Apple Silicon application ZIP | Absent |

macOS trial packages are not notarized. iOS unsigned archives are not installable signed distribution. macOS is mandatory for future releases; iOS is an additional target.

## macOS usage

Open the application matching your architecture. egui ZIPs contain Inout Next.app; keep trials separate from installed Tauri editions sharing the stable identity. Select a directory and start sharing explicitly.

Intel egui window launch/quit passes on a modern Mac. Sharing controls remain unvalidated after a pending Start attempt. ARM64 compilation/inspection is not ARM64 execution. A declared minimum11.0 does not establish runtime acceptance there.

## iOS lifecycle

The Tauri iOS host shares private storage in the foreground. Leaving the foreground stops sharing; returning requires explicit Start. Scoped document selection, background service ownership and signed physical delivery are not supplied by the unsigned build.

## Validation and distribution

Native builds use the existing Mac/Xcode SDK when no Docker cross-toolchain is available; no VM is required. Separate compilation, package/resource/architecture inspection, actual interaction, installation, signing/notarization and stores.

Keep product display data separate from stable native identity. Preserve signing continuity rather than creating new keys during renderer evaluation. See [platforms](../platforms.md), [signing](signing.md) and [release policy](release-policy.md).

Historical Apple preview results belong to their original release guides, not current platform acceptance.
