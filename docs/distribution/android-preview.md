# Android preview

## Available packages

[Alpha.1](0.1.2-alpha.1.md) provides the current egui ARM64 APK, re-signed with FileInfra’s certificate. Earlier Debug-signed installations require backup/uninstall; uninstall removes app-private data. Signature/alignment checks passed, but physical installation/upgrade remain unverified.

Historical [0.1.2 preview.1](0.1.2-preview.md) provides a Tauri arm64-v8a development-signed APK. Install it through the device's permitted APK source. It is direct distribution, not a Google Play/F-Droid candidate.

## Use

1. Select a directory; first launch prefers available system Downloads.
2. Grant the requested version-specific storage access.
3. Choose permissions and start sharing.
4. Open the displayed address on another device.
5. Stop in the app or through the notification.

The foreground service owns sharing across Activity recreation/Home. Notification shows actual sharing status with Open/Stop. The Quick Settings tile stops sharing or uses the last confirmed in-process setup; cold activation opens setup. No key is saved for unattended restart.

## Limits

API24 is declared, not minimum-device acceptance. Old WebView engines, Android10 external storage and physical grant/notification/tile/power behavior remain open. External path authorization is not SAF URI support. Generic public-resource isolation is not relaxed for external mounts.

Slint/egui native Android application adapters are not supplied by desktop trials. A toolkit target or Tauri device result cannot establish another renderer's mobile acceptance.

## Validation and signing

Build/ABI/resource/alignment/signature inspection is separate from physical execution and installed upgrades. Preserve application ID and development-certificate continuity. See [platforms](../platforms.md), [background lifecycle](android-background.md), [signing](signing.md) and [release policy](release-policy.md).

Earlier Android previews retain their original package and test scope in the linked historical release guides. They are not current device promises.
