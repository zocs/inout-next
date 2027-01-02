# Signing and application identity

## Distribution status

The latest stable release is0.1.1;0.1.2 previews retain separate package/runtime scopes. Alpha.1's Android APK uses FileInfra's certificate; older preview APKs retain their historical signing scope. Native desktop trials are unsigned/not notarized. Future releases require Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS application packages in the same release. Direct distribution is not store acceptance. See [platforms](../platforms.md) and [release policy](release-policy.md).

Checked against the linked official guidance on 2026-11-15. The repository is `inout-next`; the application's display name is **inout**. Display names, installation IDs and signing identities have separate roles.

The CLI's `--key-file` and native access-key generator provide HTTP authentication tokens. They are separate from application-signing keys and certificates.

The opt-in [Slint desktop trial](../../apps/native-slint/README.md) has separate unsigned executable/resource ZIPs, not replacement installers or store packages. It preserves product and native-identity configuration and introduces no new certificate, keystore alias, package ID or migration. Extracting or running a trial ZIP does not establish installed upgrades, signing continuity or a mobile/store channel. Source remains MIT; Slint framework distribution terms are separately included and do not determine an application's signer.

New source packages also retain the complete [public-resource codec notices](../../LICENSES/public-assets.md). Android APK inspection compares that document before signing acceptance. Licence-payload inspection, download checksums and certificate verification remain separate checks; the notice mapping changes no signer or installation identity.

## Reusing FileInfra's Android certificate

Different Android package IDs can use the same signing certificate. FileInfra uses `cc.merr.fileinfra`; the canonical direct identity for this project is `io.github.zocs.inoutnext`. With these different IDs, the applications install independently, keep separate application data and do not replace each other. Reusing the certificate does not migrate FileInfra data or make inout an update to FileInfra.

[Android signing guidance](https://developer.android.com/studio/publish/app-signing#considerations) allows certificate reuse across related applications. Updates still need the same package identity, an acceptable signing certificate or supported rotation lineage, and an appropriate higher version code. A shared certificate can also establish trust for [signature-level permissions](https://developer.android.com/guide/topics/permissions/overview#signature_permissions); review any exported components and such permissions explicitly. It does not automatically grant access to another application's private files. Sharing a private key also makes both applications depend on that key's protection and recovery.

FileInfra's Gradle configuration selects the `KEY_ALIAS` environment value, falling back to its historical `inout` entry. A **keystore alias is a key lookup name**, rather than an app display name or package ID. Changing a fallback from `dufshub` to `inout` is appropriate only when it selects the intended existing entry; it neither renames the app nor creates a new certificate. This project's branding generator never changes signing aliases or keys.

The [0.1.1-preview.4 direct APK](preview-0.1.1-4.md) verifies against FileInfra's actual 0.5.16 certificate. The owning repository uses its existing Secrets to sign; no private keystore was exported. The build100006 direct APK preserves the previous build100004 package/certificate and original unsigned package content and uses the canonical independent ID. Installed upgrades, Play app-signing enrollment, rotation and recovery arrangements remain separate from this verified certificate relationship. No FileInfra key was imported for the older `.preview` channel.

## Direct Android preview

The re-signed [0.1.2-alpha.1 APK](0.1.2-alpha.1.md) uses the same certificate as FileInfra 0.5.17: SHA-256 `e4db9054ff7070e4bee3387e928e1388facfec0526da10e4510282e9d26aed6a`. Its `.preview` package ID, version name `0.1.2`, version code `100011` and non-signature ZIP content are unchanged. Signature and 16 KiB alignment verification passed; the owning repository signed without exporting private key material. This certificate differs from the earlier alpha.1 Android Debug signer, so that installation cannot be updated directly. Back up files before uninstalling; uninstalling removes app-private data. Physical installation and upgrade remain unverified. Future updates to this channel must preserve the new certificate and advance the version code.

The [v0.1.0-preview.2 foreground APK](android-preview.md) uses the independent `io.github.zocs.inoutnext.preview` package, explicit `versionCode=100001` and a retained private RSA3072 preview certificate. Its certificate SHA-256 fingerprint is:

```text
12125fbf1e85dff4cecaab432fc4cef02ba4eb37e5e36f26f6625df94842e5a2
```

The signature is verified on the final APK, separately from its SHA-256 download checksum, manifest/resource inspection and native alignment checks. The preview installs separately from FileInfra and future production `io.github.zocs.inoutnext`; Android does not automatically migrate their private data. Updates within that historical channel require compatible package/certificate identity and an advancing version code; alpha.1’s explicitly documented certificate migration requires uninstall when incompatible. The preview certificate does not enroll an app in Play/F-Droid or establish installed-upgrade, production-signing or store acceptance.

CI produces an unsigned single-ABI APK. Direct preview signing occurs after that artifact and its source/export are accepted; private key material and passwords are not build inputs in the public repository. A preview key is separate from an HTTP access key and from a future Play upload key.

## GitHub-held Android signing material

GitHub repository Secrets are not downloadable keystore files. A signing job
in the repository that owns them can use the keystore and password variables
without exporting private material. The signed APK contains the public
certificate, which can be compared with the actual released FileInfra APK.

Current Android background source preserves the existing `.preview` channel.
An explicit direct build uses canonical `io.github.zocs.inoutnext`, installs
alongside preview and uses the verified FileInfra certificate in preview.4
without breaking preview upgrades. This does not migrate files. Every later
update to the direct app must preserve that channel's package and signing
continuity. Play upload-key reuse does not alone prove installed-app certificate
continuity. The [background guide](android-background.md) records build scope.

## Apple source builds

The local iOS source composition uses the canonical Bundle ID and explicit build number 100002, compiles a statically linked simulator app and uses only local simulator test-runner signing. No production team/profile/certificate, signed device archive or TestFlight upload is established. The Intel macOS source app/DMG and relocated native launch/quit check likewise do not establish publisher signing/notarization, installed upgrades or a sandboxed store profile. See [Apple source validation](apple-preview.md).

## Channels and platforms

| Platform or channel | Reuse relationship | Identity that must remain explicit |
| --- | --- | --- |
| Android direct APK | One developer certificate may sign multiple package IDs | Each package ID, version code and certificate/rotation lineage |
| Google Play | The upload key authenticates an AAB upload; Play signs installed APKs with the app-signing key | The actual Play app-signing certificate, separate from the upload certificate |
| F-Droid | Default repository-produced APKs use F-Droid's application key; verified reproducible upstream APKs can retain the upstream signature | Same-ID cross-channel updates require compatible application signatures |
| Apple platforms | A developer team's appropriate distribution certificate may sign multiple applications | Each Bundle ID, team, matching provisioning profile and entitlements; direct distribution and App Store channels differ |
| Windows | An appropriate Authenticode publisher certificate can sign multiple products | Package/install/upgrade IDs determine coexistence; signatures authenticate the publisher |
| Linux | Debian/repository or update metadata signing belongs to its distribution channel | Package identity and channel trust; an Android keystore is not a Linux or Apple signing identity |

If the Android application should update across Play, direct downloads and F-Droid under one ID, decide the app-signing key before enrollment. [Android's Play App Signing guidance](https://developer.android.com/studio/publish/app-signing#app-signing-google-play) explains supplying an existing developer-held key when the same key is needed across stores. A matching upload-key fingerprint alone does not prove that users receive matching signatures.

[F-Droid reproducible builds](https://f-droid.org/en/docs/Reproducible_Builds/) verify the rebuilt APK against an upstream APK and its signature. This requires actual matching build bytes; using the same alias or source commit does not establish reproducibility. F-Droid application signing is also distinct from the repository/index signing key.

[Apple certificates](https://developer.apple.com/help/account/certificates/certificates-overview/) belong to an individual or team according to their type. Every app still needs the correct identifier, profile, capabilities and distribution channel. An Android keystore cannot be used as an Apple signing certificate.

The [branding contract](../branding.md) preserves installation identity across display renames. Signing and store registration remain separate acceptance gates in [store readiness](store-readiness.md).
