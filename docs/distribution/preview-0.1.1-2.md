# inout 0.1.1 preview.2

[Download the prerelease](https://github.com/zocs/inout-next/releases/tag/v0.1.1-preview.2).
This release adds Android background sharing, browser/copy/QR controls and
compact mobile settings, and supplies a rebuilt Intel macOS DMG.

| System | Release asset | Scope |
| --- | --- | --- |
| Android ARM64 | `inout-next-0.1.1-100003-android-arm64-direct.apk` | Signed direct APK, min API24 / target36; physical/minimum-OS validation pending |
| macOS Intel | `inout-next-0.1.1-macos-x64.dmg` | Build, mounted-resource inspection and relocated launch/quit pass; publisher signing/notarization unverified |

Windows, Linux and Apple Silicon packages remain in [preview.1](preview-0.1.1.md).
No signed iOS device package is included. `PREVIEW-README.txt` supplies usage;
`ANDROID-SIGNATURE.json` records the public certificate and candidate checksums.
`SHA256SUMS.txt` covers all four other attachments.

## Android installation and use

The direct APK uses `io.github.zocs.inoutnext`, version 0.1.1 / build 100003. It
installs independently of the older `.preview` app and FileInfra, with no
automatic file migration. Keep the preview if you need its private data. Later
direct updates must retain this package/certificate and advance the version code.

Start shares app-private storage and creates an ongoing foreground-service
notification. Tap an address to open the browser, or use Copy. The LAN QR
contains only the public URL; scan on the same Wi-Fi and enter a configured
key separately. Home or switching apps retains an owned session. Stop or the
notification Stop action cancels sharing and incomplete work. Task removal,
force-stop, process death, timeout and battery policies can end sharing. Android
15+ limits background dataSync duration; indefinite operation is not promised.

Language/theme choices use the compact settings sheet. Slate/Indigo surfaces
and grouped cards retain the floating Start/Stop action. Supported uploads and
management can use an optional key; deletion requires keyed authentication.
HTTP remains unencrypted. SAF folders, local import and a local manager remain
pending. See [background usage](android-background.md).

## Signature and validation

The final APK is **16,704,896 bytes**, verifies with signature schemes v2/v3,
and matches the certificate of FileInfra's actual 0.5.16 ARM64 release:

```text
e4db9054ff7070e4bee3387e928e1388facfec0526da10e4510282e9d26aed6a
```

FileInfra's owning repository signs with its existing Secrets; no keystore is
exported. Signing preserves every original APK entry. Final package/version,
permissions, private dataSync service, sole ARM64 ABI, 37 resources / 1,120,376
bytes and 16 KiB alignment pass inspection. One certificate can sign distinct
package IDs; Play upload keys and store enrollment remain separate. See
[signing continuity](signing.md).

[API36 x86_64 CI](https://github.com/zocs/inout-next/actions/runs/50120122122)
passes both channels: 2,097,356-byte transfers, suffix ranges, collision
protection, native copy/open, browser/Home access with Activity destruction,
over 30 seconds of background status/Range sampling, notification Stop, restart
persistence and incomplete-upload cleanup. Four optimized ABI/channel packages
build and pass inspection. Runtime tests use temporary emulator certificates;
the distributed ARM64 signature is verified separately. Physical ARM64, minimum
Android, real 16 KiB, two-device Wi-Fi, notification denial, installed upgrades
and prolonged battery behavior remain open.

Intel macOS app/DMG checks pass with the exact 37-file / 1,120,372-byte local
export, a relocated window and native exit code zero. iOS26.5/x86_64 builds,
installs and passes three native cases with no skips or expected failures; iOS
remains foreground-only. Full macOS control automation, physical Apple devices,
scoped documents, signing and store acceptance remain separate. See
[Apple validation](apple-preview.md).

Default CLI/native port is **5050**. Occupied bindings advance by one across at
most 20 consecutive ports; use the successful displayed address. Older releases
retain their own packages and recorded behavior.
