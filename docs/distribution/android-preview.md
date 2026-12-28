# Android foreground preview

Current 0.1.1 uses Vite + React static pages, retains the existing resource paths and separates regular service delivery from transitional native hosts. See [current release scope](0.1.1.md). Historical package/device results below retain their original checkpoint scope.

This page preserves the published 0.1.0-preview.2 behavior.
[Preview.4](preview-0.1.1-4.md) supplies the current signed direct APK. Current
[background-sharing source](android-background.md) adds notification-owned
sharing, connection copy/open/QR controls and compact settings; the older APK
does not gain those changes automatically.

[Download v0.1.0-preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.2). This experimental inout Android arm64 preview has package version `0.1.0` and shares files in the app's own storage with a browser on another device. The [desktop preview](preview.md) remains a separate download. Android's native foreground Service, SAF folder grants, local file import/manager and store distribution are later milestones.

This release uses the transitional Tauri/System WebView host. The separate [Slint native desktop trial](../../apps/native-slint/README.md) controls the extracted Rust host/session without WebView, but has no validated Android composition or APK. Slint's API26/Skia, Android input/accessibility, Service/SAF, arm64 and 16 KiB runtime require independent work. The released preview's API24 minimum, `.preview` ID, certificate and foreground lifetime below remain its actual scope.

Pinned Slint Android uses native-activity and source-level IME/Back forwarding. Its included royalty-free2.0 terms permit general-purpose mobile apps with attribution; actual app input/TalkBack, persistent Service/SAF, device/API26/16KiB, F-Droid free-source/channel selection and store checks remain separate. The [Windows source fixes](../native-gui.md#windows-default-renderer-and-input) do not add a Slint APK or alter this preview's signing/installation identity.

Historical [serial CI at d42048d](https://github.com/zocs/inout-next/actions/runs/44239092778) built the Tauri arm64 composition. Its 16,149,852-byte APK has 36 exact web resources and one 13,304,800-byte Rust library. The package is unsigned and has no signature-based installation clearance; [historical CI measurements](size-and-runtime.md#windows-fallback-and-input-ci-packages) retain its separate provenance. It does not replace the signed preview.2 download or establish a Slint Android build, new emulator/device validation or store acceptance.

## Install and connect

1. Use an arm64 Android device. The declared minimum is Android 7 / API24; actual runtime validation currently uses API36/x86_64, so minimum-OS and physical arm64 operation remain unverified. Keep Android System WebView current.
2. Download [the arm64 APK](https://github.com/zocs/inout-next/releases/download/v0.1.0-preview.2/inout-next-0.1.0-preview.2-android-arm64.apk) and [SHA256SUMS.txt](https://github.com/zocs/inout-next/releases/download/v0.1.0-preview.2/SHA256SUMS.txt). The release also includes this guide as `ANDROID-PREVIEW.md`. Verify the APK checksum, then open it; if Android asks, allow installation from the browser or file manager you used. This is direct APK distribution, outside Play/F-Droid.
3. Put the sharing phone and the other device on the same local network. Open **inout**; **App storage** identifies the files being shared.
4. Enable **Allow uploads** and/or **Allow file management** as needed, then generate or enter an access key. Writes require a key. Start sharing and open a displayed local-network address in the other device's browser; enter the key there.
5. Keep inout on screen while transferring. **Stop sharing**, Home or root Back closes sharing and cancels incomplete transfers. Returning leaves the service stopped until you choose **Start sharing** again.

The native app controls sharing; the other device's browser lists files, creates folders, uploads, downloads, copies files, renames/moves supported entries and deletes them. The current app-private provider supports file/directory moves and file copy; directory copying is unavailable. There is no native picker or import action for existing files elsewhere on the phone. HTTP access keys control access but do not encrypt files or credentials in transit.

Saved files remain after Stop, process restart and Activity recreation. Delete files through the remote manager when sharing is active. Clearing Android application data or uninstalling removes them. Fresh host-page/process creation resets in-memory access-setting drafts; configure a new session explicitly. The preview's data is separate from FileInfra and future production inout.

## Identity and package checks

| Item | Value |
| --- | --- |
| Installed display label | `inout` |
| Repository/distribution slug | `inout-next` |
| Preview application ID | `io.github.zocs.inoutnext.preview` |
| Production identity retained separately | `io.github.zocs.inoutnext` |
| Android version name / code | `0.1.0` / `100001` |
| Release tag | `v0.1.0-preview.2` |
| Tested build source | [`4dd4b51`](https://github.com/zocs/inout-next/commit/4dd4b518236d558d65b73cc47558d67b14594907) |
| Compile / target / minimum API | `36` / `36` / `24` |
| Distributed ABI | `arm64-v8a` |
| Runtime | Rust library, static Next export and Android System WebView |

The retained preview certificate's SHA-256 fingerprint is:

```text
12125fbf1e85dff4cecaab432fc4cef02ba4eb37e5e36f26f6625df94842e5a2
```

This certificate and `.preview` ID are independent of FileInfra/production/store signing. An APK checksum identifies a download; a certificate fingerprint identifies its signer. See [signing and channels](signing.md) for coexistence and upgrade requirements.

Each accepted APK is checked for the expected preview manifest/label/version/APIs, exact raw web names/lengths/SHA-256 values, one ABI, every native ELF LOAD segment and uncompressed native ZIP 16 KiB alignment. The manifest has `INTERNET` plus AndroidX's app-specific signature-protected internal receiver permission. No storage/media/location/foreground-service permission is requested by this scope. Package alignment is separate from execution on a 16 KiB device.

## Verification scope

The distributed signed arm64 APK is **16,135,122 bytes (15.39 MiB)**, with one 13,216,272-byte Rust library and 35 raw web files totalling 1,052,299 bytes. It comes from tested source `4dd4b518236d558d65b73cc47558d67b14594907` in [CI 43704226914](https://github.com/zocs/inout-next/actions/runs/43704226914). All six targets complete serially: Linux45 / Windows37each / macOS43each core tests, 32 native tests on every desktop target, 53 Python tool tests, 91 Chromium cases and seven Kotlin resource tests pass. Both actual Android Cargo compilation children preserve their lockfiles. Signing preserves every preexisting APK file, and the signed package passes resource/manifest/ABI/signature/16 KiB alignment inspection. The release tag adds product documentation without changing the tested application's non-Markdown files. [Size/runtime guidance](size-and-runtime.md) distinguishes this delivery from local validation builds.

APK SHA-256:

```text
2182b6088578e7b37525fafe9512f6e57707bb7f226e1e555c7bc46c1e103711  inout-next-0.1.0-preview.2-android-arm64.apk
```

Actual runtime verification uses a separate locally built optimized x86_64 APK with the same application code, on an API36 emulator with 4 KiB pages accessed through ADB forwarding. It verifies 26 HTTP checks and seven browser operation groups: authentication and origin policy, upload/download/Range hashes, file copy/rename/move, directory move/delete and runtime-resource separation. The signed x86_64 candidate passes eight lifecycle groups covering Stop/restart, Home/Back, incomplete-upload cancellation and persisted-file SHA-256, plus true Activity destruction/cold launch without the earlier native renderer exit failure. Five immediate Back/return cycles are also verified. Accessibility checks cover font scale1.3, increased display density, landscape, system bars and the keyboard. Host checks include 32 native and 91 Chromium cases; the latter include two separate Android native-command fixtures.

These results establish that emulator/release-APK combination. Physical arm64, actual 16 KiB operation, two-device Wi-Fi, API24/other WebView combinations, installed upgrades, AAB and store acceptance remain unverified. The [platform matrix](../platforms.md), [roadmap](../../ROADMAP.md) and [store gates](store-readiness.md) track those milestones. iOS has no released artifact.

## Build from source

Current source builds the static React manager with Vite, preserving `out/index.html`, underscore-prefixed `_next/` assets, the bounded raw-resource index and existing installation/signing values. The index includes the separately loaded native-host chunk; local checks verify all six exported resources without producing or validating a new Android APK. The signed preview and historical Android CI/runtime results above retain their Next-built resources.

Use pinned Rust1.99.1, Node26.13.1, JDK17, Android API36/build-tools36.0.0 and NDK28.2.13676358. The committed text scaffold uses AGP8.13.1, Kotlin2.2.20 and Gradle8.14. Install the `aarch64-linux-android` Rust target and the corresponding SDK/NDK tools first. CI provisions Android command-line tools build13114758 and platform tools in an isolated SDK directory through a fixed-commit setup action before the locked target build.

```sh
npm ci --prefix apps/web
npm ci --prefix apps/desktop
python3 scripts/build_android.py --abi aarch64 --export build \
  --sdk /path/to/android-sdk --java-home /path/to/jdk17 \
  --fetch-wrapper --report .local/verification/android-build.json
```

The helper fetches only the checksum-pinned official Gradle wrapper when requested, creates the bounded web index, invokes real single-target locked Cargo children, preserves both lockfiles and inspects the unsigned APK. The report identifies the exact output and checks. Signing is a separate private operation. Build-tool tests use real temporary files/recording children/ZIP/ELF inputs; Kotlin assets tests use the production bounded-stream installer. A GitHub source build is separate from an actual F-Droid recipe and reproducible APK acceptance.

Current source maps `LICENSES/public-assets.md` into Tauri resources outside the raw `web/` tree. Android preflight rejects a missing mapping or a missing/linked notice; APK inspection requires `assets/LICENSES/public-assets.md` to match the complete source document. This covers the shared HTTP gzip dependencies and preserves the existing web/index, package ID and signing contracts. Local metadata/synthetic-APK tests verify the new notice pipeline; the signed download and earlier CI/device results above precede it, with no new Android build or device acceptance.

When reporting a test problem, include the release asset, Android/API and System WebView version, network type, sharing permissions, approximate file size and repeatable steps. Keep access keys and private filenames out of public reports.
