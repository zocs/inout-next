# Android background sharing

Current 0.1.1 uses Vite + React static pages, retains the existing resource paths and separates regular service delivery from transitional native hosts. See [current release scope](0.1.1.md). Historical package/device results below retain their original checkpoint scope.

Preview.6 source fixes Unix large-folder startup, moves initialization off the runtime thread, remembers native folder choices and defaults desktop sharing to LAN/QR. Android adds user-initiated external folder authorization and native selection; build100008. Ubuntu18.04/glibc2.27 service compatibility is verified separately from Tauri/WebKitGTK desktop support. See [preview.6](preview-0.1.1-6.md) for per-platform packages, signing and runtime limits.


The [0.1.1-preview.4 release](preview-0.1.1-4.md) supplies a signed ARM64 direct
APK. These changes follow the older Android preview.2 and desktop 0.1.1 preview.1.
Those older downloads retain their recorded behavior. Current Android source
uses package version 0.1.1 and explicit build code100008; preview.3 uses100004
and the released
preview.2 direct APK uses100003.

## Sharing and connection controls

Start shares the selected folder (app-private by default) and establishes an Android foreground
`dataSync` service with an ongoing notification. Home or switching to another
app keeps the listener active while the service owns the session. Tap an address
to open the browser on this device, or use its copy button. A QR code appears
for a LAN address; its row's QR button selects another interface address.

QR codes contain only the public HTTP address. They do not contain access keys
or authentication sessions. Scan from another device on the same Wi-Fi, and
enter a configured key separately. HTTP remains unencrypted. The local address
is useful for testing in this device's browser and is not advertised as a QR
address for other devices.

Stop sharing or the notification's Stop action cancels the listener and
incomplete transfers. Saved files remain in the selected directory. Private files are removed by app-data clearing/uninstall; external files remain until deleted. Returning after
Stop does not automatically restart. Removing the task, force-stop, process
death or Android's service timeout can end sharing. Android 15+ imposes a
background time budget on `dataSync` services; indefinite sharing is not
promised. Battery policies and physical-device behavior need separate checks.

The manifest requests all-files access on Android11+ or legacy READ/WRITE access through API29 for user-selected external folders, plus Internet, foreground-service/data-sync and notification
permissions. Notification permission is requested once after user-initiated
Start on Android 13+. Denial does not stop the foreground service; Android
still lists it in system task controls.
No camera, location or battery-optimization exemption is
requested by these changes. No boot-time or sticky automatic start is declared.

## Mobile interface

The header has one compact settings button. Language and theme choices use an
application-styled sheet with selected indicators, comfortable touch targets
and focus restoration. They retain the same preference identifiers and do not
reset sharing settings. Grouped surfaces, connection actions and a persistent
bottom Start/Stop action follow familiar mobile patterns. The renderer remains
Tauri's platform WebView.

## Build and automatic validation

Preview.3 restores the mobile floating action to content width and
reduces presentation work: unchanged status skips React commits, slow refreshes
do not overlap, and hidden pages skip queries. Visibility return refreshes
status; this does not suspend the native foreground Service. Both channels pass
fresh API36 emulator tests and compact-action bounds checks; the previous
preview.2 download retains its older full-width action.

Preview.4 retains those controls and refresh changes, applies theme choices
before paint and briefly suppresses button background interpolation. In the
same-emulator ABBA comparison against build100004, final build100006 reduces
theme-change frame p95 from220.1–220.9ms to84.0–85.6ms. Scroll remains variable;
no scroll improvement or60fps pass is established. The original memoized SVG
QR remains. See [performance scope](performance-testing.md).

The locked builder supports Linux and macOS NDK host layouts with JDK 17, API 36,
build-tools 36.0.0 and NDK 28.2.13676358.

```sh
python3 scripts/build_android.py --abi aarch64 --export build --fetch-wrapper \
  --sdk /path/to/android-sdk --java-home /path/to/jdk17 --report .local/android-build.json
```

The default channel preserves `io.github.zocs.inoutnext.preview`. `--channel
direct` builds the already-declared canonical `io.github.zocs.inoutnext`; it
installs separately and does not migrate preview files or silently replace the
preview signer. Both outputs remain unsigned until an explicit signing step.

The manually dispatched Android runtime workflow builds both ABIs and channels,
then exercises native settings, copy/open, transfers, Home/background lifetime,
notification Stop, restart persistence and incomplete-upload cleanup on an
isolated API 36 x86_64 emulator. Its temporary test certificate is not a release
certificate. The runtime probe rejects physical-device targets and records
accessibility XML instead of screenshots.

Current local checks pass 140 browser cases, including independent QR decoding,
and native Rust lifecycle/address-boundary checks. x86_64 and ARM64 APK builds
and resource/manifest/native alignment checks pass; target runtime verification
is tracked separately. Local macOS emulator acceleration failed and software
boot did not complete, so those attempts establish no Android runtime pass.

[API 36 emulator CI](https://github.com/zocs/inout-next/actions/runs/50355285103)
passes both preview and direct channels. It verifies 2,097,356-byte transfers,
suffix ranges, collision rejection, native copy/open, browser/Home continuity,
notification Stop, restart persistence and incomplete-upload cleanup. Each
channel retains status and Range access for over 30 seconds after Home with
Activity destruction enabled. Four optimized ABI/channel packages pass build
and inspection; reuse requires matching production source and APK checksums.
This establishes x86_64 emulator behavior, separately from ARM64 physical-device,
minimum-OS, real 16 KiB, notification-denial and long-running battery-policy tests.

## Signing continuity

Google permits one certificate to sign multiple package IDs. FileInfra's
`cc.merr.fileinfra` and the canonical inout ID coexist; sharing a certificate
does not transfer data or make one app an update to the other. Existing preview
updates require the retained preview certificate. A FileInfra-signed direct
candidate must keep its own package/code/certificate relationship afterward.

GitHub Secrets cannot be read back as private-key files. A signing job in their
owning repository can use them without exporting the keystore. Play upload keys
remain distinct from the certificate that signs installed apps. See
[signing and channels](signing.md) and [store requirements](store-readiness.md).
