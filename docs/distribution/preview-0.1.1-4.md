# inout 0.1.1 preview.4

[Download the prerelease](https://github.com/zocs/inout-next/releases/tag/v0.1.1-preview.4).
Theme changes now apply before painting and avoid interpolating every button
background. Ordinary hover/press transitions return afterward. The compact
floating Start/Stop action, styled settings and memoized vector QR are retained.
Older releases keep their own attachments and behavior.

| System | Release asset | Verified scope |
| --- | --- | --- |
| Android ARM64 | `inout-next-0.1.1-100006-android-arm64-direct.apk` | Signed direct APK, min API24 / target36; emulator runtime is tested on the x86_64 sibling |
| macOS Intel | `inout-next-0.1.1-macos-x64.dmg` | Build, mounted resources, relocated window and native quit |
| macOS Apple Silicon | `inout-next-0.1.1-macos-arm64.dmg` | ARM64 target compilation, mounted resources/architecture/system imports; target runtime pending |

Windows and Linux packages remain in [preview.1](preview-0.1.1.md). No signed iOS
device package is included. `PREVIEW-README.txt` supplies usage,
`ANDROID-SIGNATURE.json` records public signature/checksum information, and
`SHA256SUMS.txt` covers all five other attachments.

## Measured theme improvement

[Final Android CI](https://github.com/zocs/inout-next/actions/runs/50355285103)
builds and inspects four ABI/channel APKs, passes both functional suites, and
compares build100006 against preview.3/build100004 in ABBA order on one API36
x86_64 emulator with normal animation scale1.

| Two trials per APK | Prior100004 | Final100006 |
| --- | ---: | ---: |
| Frames for24 theme changes | 106–111 | 47–48 |
| Theme-change frame p95 | 220.1–220.9ms | 84.0–85.6ms |
| Scroll frame p95 | 154.2–240.1ms | 169.3–275.7ms |
| New frames during sharing idle | 0 | 0 |

Theme-change p95 improves by about61%, with roughly55–58% fewer rendered frames.
Scroll remains variable and has no demonstrated gain. These Android HWUI
timestamps come from a hosted software-rendered emulator; they do not establish
a60fps pass or predict exact physical-device frame rates.

Separate desktop Chromium tracing for24 theme choices records140→96 Paint
events and21.6→17.2ms aggregate paint CPU time. Typecheck, static production
build, all140 browser cases and70 tooling cases pass. The
[performance guide](performance-testing.md) defines sample scope and includes
the fixed-APK pixel/density experiment.

## Android installation and sharing

The signed APK uses `io.github.zocs.inoutnext`, version0.1.1 / build100006, with
the same certificate as preview.2/preview.3 direct APKs and a higher build code.
Physical installed-upgrade testing remains separate. The older `.preview` app
and FileInfra have independent private data; no automatic migration occurs.

Start shares app-private storage and creates an ongoing dataSync notification.
Tap an address to open the browser or use Copy. Scan the LAN QR from another
device on the same Wi-Fi; it contains the public URL without an access key.
Home or switching apps retains an owned session. Stop or notification Stop
cancels the listener and incomplete transfers. Task removal, force-stop, process
death, Android timeouts and battery policy can end sharing. Android15+ limits
dataSync duration, so indefinite background operation is not promised.

Uploads and supported management can use an optional key; deletion requires
keyed authentication. HTTP is unencrypted. SAF folders, local import and a
local manager remain pending. Default port remains5050 and advances by one
across at most20 occupied bindings; use the successful displayed address.
See [background sharing](android-background.md).

The final **16,704,896-byte** APK verifies with signature schemes v2/v3 and
preserves every original unsigned archive entry. Existing FileInfra Secrets
sign inside their owning repository; no private keystore is exported. The
certificate matches previous direct APKs and the actual FileInfra0.5.16 release:

```text
e4db9054ff7070e4bee3387e928e1388facfec0526da10e4510282e9d26aed6a
```

Final identity, permissions, private dataSync service, sole ARM64 ABI,
37 resources / 1,121,744 bytes and16KiB alignment pass inspection.
Both-channel emulator suites cover settings, native copy/open,
2,097,356-byte transfers, suffix ranges, collisions, browser/Home with Activity
destruction, over30 seconds of status/Range sampling, notification Stop,
persistence and incomplete-upload cleanup. Emulator certificates differ from
the distributed ARM64 certificate, which is verified separately. Physical
ARM64, minimum Android, real16KiB, two-device Wi-Fi, notification denial and
long-running battery behavior remain open.

## Apple verification

Both macOS DMGs match the current37-file / 1,121,740-byte export and pass mounted
identity, architecture and system-import checks. Intel window/relocation/native
quit passes; ARM64 is compiled on Intel and has no target execution result.
Publisher signing/notarization and installed upgrades remain separate.

iOS26.5/x86_64 builds, installs and passes three native functional cases with no
skips or expected failures, using the same local export. iOS remains
foreground-only. Physical Apple devices, scoped document grants, full macOS
control automation, signing/TestFlight and store acceptance remain open. See
[Apple validation](apple-preview.md) and [platform readiness](../platforms.md).

## Later source changes

The unreleased UI also adopts frosted materials, short state labels and folded
sharing guidance, with Start/Stop placed before settings. None of these material/
copy changes are included in preview.4 packages or extend their device clearance.

Unreleased source adds a larger primary QR, collapsed address switching, an enlarged
scan dialog and a finite startup pixel signal. These changes are not present in the
preview.4 packages described below and do not establish target-device scan/motion
or new installation/signing clearance.
