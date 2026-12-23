# inout 0.1.1 preview.5

[Download this prerelease](https://github.com/zocs/inout-next/releases/tag/v0.1.1-preview.5).

This preview brings the frosted Fluent/macOS inspired presentation, concise state
labels, folded sharing guidance and prominent QR/primary-address selection.
Secondary addresses are collapsed; an enlarged QR dialog supports keyboard close.
Start/Stop precedes settings without covering fields. Current static build/typecheck,
154 browser cases and 70 Python tooling cases pass.

| Asset | Build and verification scope | Limits |
| --- | --- | --- |
| macOS Intel DMG | Local release build, exact 37-resource export, system-library imports, relocated visible window and native quit | Unsigned and not notarized; full native control tests remain blocked by test-runner filesystem permission |
| iOS ARM64 unsigned app ZIP | Local Xcode 26.6/Rust release build, stable Bundle ID/build100007, exact resources and system-library imports | Compilation artifact; requires appropriate signing/provisioning to install; no simulator or physical-device execution in this preview |
| Linux x64 DEB and AppImage | Native Linux release compilation and packaging; DEB resources match the static export and executable dependencies resolve on the builder | Built on a current Linux host, GLIBC_2.39 symbols required; no installation/GUI/old-Linux compatibility claim |
| Linux x64 server ZIP | Relocated server starts, serves UI and exact file bytes, then exits cleanly | CLI service, separate from desktop GUI/install validation |
| Android ARM64 preview unsigned APK | Existing SDK36/NDK28/JDK17 native build, build100007, exact resources, manifest and 16 KiB ELF/ZIP alignment inspection | Unsigned inspection artifact, cannot install as supplied; no signer continuity, upgrade, device/background/16 KiB runtime claim |

All packages contain the same 37-resource static export (1,135,398 bytes). The
Android preview identity remains separate from the canonical direct channel.
No installation identifier, upgrade UUID or signing identity was changed.
Existing preview.4 direct signed APK and Apple Silicon DMG remain available in
their own release; this preview includes no new signed Android direct APK or
Apple Silicon macOS build. Checksums accompany every artifact.

## Start sharing on macOS

Copy the app out of the DMG before using it. Choose an existing, readable **shared
folder**, then select **Start sharing**. The button stays disabled before folder
selection or while the port is invalid. Use **Share on the local network** for
another device to scan; local-only sharing does not produce a LAN QR.

Keep the selected folder separate from application/web resources. A shared parent
containing the app or its resources is rejected by the storage isolation contract.
If starting reports an error, retain its exact message and check folder permissions,
resource separation and the selected port. The current user-reported start issue
has not been reproduced in a native control test; a successful package/window
probe does not establish folder-picker/start/transfer clearance.

## Remaining platform work

Network address snapshots are collected at start; network changes/classification
remain pending. Real two-device scanning, native WebView frame/energy measurements,
installed upgrades, production signing/notarization and store acceptance remain
separate milestones. iOS keeps its foreground-only sharing contract.
