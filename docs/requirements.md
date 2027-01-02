# Requirements

## Product scope

Share a selected folder or supported file selection over a local network. Receiving devices use a browser. The service is independent Rust code; Tauri is transitional and Slint/egui are optional renderer evaluations.

## Release requirements

Every new release, including previews and framework trials, must contain Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS application packages in the same release. Missing a platform blocks publication. An older-release link, CLI package or compilation record cannot substitute for an application package.

| Platform | Required distribution |
| --- | --- |
| Android | arm64-v8a APK, with signing status stated |
| Windows | Separate x86/x64 portable application packages |
| Linux | AppImage, with glibc/runtime requirements stated |
| macOS | Intel and Apple Silicon packages, or an inspected universal app; signing/notarization status stated |
| iOS | ARM64 device IPA, unsigned with explicit self-signing installation instructions |

Keep modern Linux and old-glibc compatibility packages distinct for both native previews. Preserve stable native identities and signing channels. An authorized certificate migration must state the actual signer, package/version values, upgrade incompatibility and backup requirements; alpha.1’s migration is recorded in [signing](distribution/signing.md). Build exact source/resources, prefer queued Docker builds, and retain at most two project cache versions. Historical partial trials retain their original scope.

## Sharing workflow

FileInfra is the minimum functional reference for native clients: real notification/tray service status with Open/Stop, a tools workspace reachable from sharing, first-launch Downloads, detected Downloads/Pictures/DCIM/Documents shortcuts, directory grant checks, and access/transfer records. Do not count a visual placeholder or target compilation as completion of these behaviors.

- First launch prefers an available system Downloads directory; a remembered explicit choice takes precedence. Starting is always explicit.
- Offer detected common directories and platform-specific authorization on selection. Selected files form a flat read-only namespace without sibling access.
- egui Share groups selection, permissions and connection. Desktop Start/Stop stays beside selection and permissions; mobile keeps a fixed action area. Activity contains transfer and access records; Settings contains appearance, language, closing behavior and About.
- Every address can display its own QR. Preferred address selection changes presentation without restarting the listener; alternatives fold by default.
- Files prefer7100 and tools7200. Bounded occupied-port fallback must report actual ports in links and QR.
- Stop interrupts unfinished work and owns cleanup. Desktop closing offers background or stop-and-quit with an optional remembered choice; no separate background toolbar action. Background requires a reachable native status control.
- Copy/browser/QR icon buttons retain accessible names, hover help, keyboard focus and at least44px mobile targets; no filesystem or authorization behavior belongs to the presentation.

## Permissions and storage

All applicable APIs enforce authentication, independent permissions, root containment and transfer limits. UI visibility is not authorization. Disabled modules have no mounted routes or available UI actions. Deletion requires configured-key authentication; HTTP does not encrypt files or credentials.

Only storage/provider interfaces open user paths, including native picker enumeration. Android Quick Settings can stop an active service; inactive/cold use opens explicit setup. Uploads/copies stage before collision-safe publication. Cancellation retains provider-work and ancestor-reservation ownership until completion. Public resources stay isolated from shared files; symlinks and unsafe aliases are rejected.

Default upload ceiling is1TiB, configurable in CLI. Filesystem limits and free space apply. A3GiB integrity/range probe is evidence beyond the old2GiB policy, not70+GiB endurance or durable resume.

## Browser and tools

Local page switches preserve unsent tools text and QR input. Hidden tools do not poll shared text; leaving the authorized session clears mounted state. Failed settings persistence must not retry every frame; show a recoverable error and explicit retry.

Egui enables the tools page on first use and when older preferences contain no choice. Persist an explicit disabled choice. Address rows keep Copy, Open in browser and QR to the right with spacing, accessible names and hover help. The web manager keeps Shared folder and Tools as adjacent navigation entries across both pages; narrow layouts retain both available entries above the content. Use actual listener ports for cross-port navigation and hide unavailable modules.

The static React manager supports browsing, streaming, capability-aware management and bounded previews through the authorized content API. Validate listings and mutation receipts against requested destinations. Uncertain outcomes require recovery rather than a false success message.

Optional tools provide session text and local QR generation. Shared text is bounded to32KiB, uses revision/origin/auth checks and clears at Stop. PDF preview is bounded to32MiB. Office/archive/HEIC previews are unavailable; image/media depend on browser codecs.

## Platform acceptance

Native Windows executables must embed an application manifest activating Microsoft.Windows.Common-Controls v6 for TaskDialogIndirect. Packaging validates the actual PE manifest; compilation alone does not prove Windows loader or renderer readiness. Egui requires OpenGL 2.0+; a Microsoft Basic Display Adapter is not accepted as a tested graphics configuration.

Compilation, package inspection, actual execution, installation/upgrades, signing and physical-device validation are separate results. Framework adoption requires usable adapters on Android/Windows/Linux/macOS/iOS plus input/accessibility, dependency and performance acceptance.

Android must recheck selected-storage grants and own sharing lifecycle. Back/gesture keeps the native event loop alive while moving the task to background; returning must remain responsive. Native key/text dialogs are an acceptable input adapter when toolkit IME composition fails; cancellation must preserve drafts and empty confirmation must remain distinct from cancellation. A toolkit Android target does not provide those adapters. Mobile scroll content must fill the space between the header and bottom navigation; verify actual action geometry across phone sizes. macOS requires explicit architecture and runtime checks; unsigned compilation is not notarized delivery. See [platforms](platforms.md) and [framework evaluation](native-gui.md).

A universal macOS application may cover both desktop architectures after inspection. Simulator packages do not replace an ARM64 device IPA. An unsigned IPA is accepted with explicit self-signing instructions. Egui has no iOS adapter. The transitional iOS host can supply the required unsigned device IPA, with its foreground/private-storage scope stated explicitly. Historical releases retain their original scope.

Desktop sharing actions stay adjacent to source selection and permissions. Wide layouts reserve the right column for QR/actions, compact desktop stacks them near selection, and mobile keeps fixed bottom actions. Predefined paths use explicit labels, icons and selected states. State-driven transitions honor Reduce motion without delaying service ownership changes.
