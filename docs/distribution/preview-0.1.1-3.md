# inout 0.1.1 preview.3

[Download the prerelease](https://github.com/zocs/inout-next/releases/tag/v0.1.1-preview.3).
This update restores the compact floating Start/Stop action and reduces redundant
native UI work. It includes a signed Android ARM64 direct APK and rebuilt Intel
macOS DMG. Older releases retain their own attachments and behavior.

| System | Release asset | Scope |
| --- | --- | --- |
| Android ARM64 | `inout-next-0.1.1-100004-android-arm64-direct.apk` | Signed direct APK, min API24 / target36; physical and minimum-OS checks remain separate |
| macOS Intel | `inout-next-0.1.1-macos-x64.dmg` | App/DMG build, mounted resources and relocated launch/quit pass; publisher signing/notarization unverified |

Windows, Linux and Apple Silicon packages remain in [preview.1](preview-0.1.1.md).
No signed iOS device package is included. `PREVIEW-README.txt` provides usage,
`ANDROID-SIGNATURE.json` records public signature/checksum information, and
`SHA256SUMS.txt` covers the four other attachments.

## Interface and performance

Start/Stop uses content width, 20px inline padding and at least 48px touch height.
It keeps sticky placement and safe-area clearance with smaller corners and
shadow. In the API36 emulator's 1080px screen, the installed Start button measures
389px wide and Stop measures384px; both have129px visible height.

Unchanged native status retains React state and skips commits. Slow status
queries do not overlap, hidden pages skip polling, and return requests fresh
state, including notification Stop. Explicit Start/Stop does not wait for a
slow status query; older replies cannot replace newer action results. Address
and QR components memoize unchanged inputs. UI polling does not own the native
listener or foreground Service.

The static production build, typecheck, 60 tooling cases and all139 browser
cases pass. Instrumented browser checks show zero extra React commits across
three identical status refreshes, while changed settings reconcile. Slow-query
and hidden-page behavior are tested separately. These results do not establish
physical-device frame-rate, CPU or battery improvements.

## Android installation and use

The APK is version0.1.1 / build100004 with package `io.github.zocs.inoutnext`.
It has the same certificate and package as preview.2's direct APK, with a higher
build code. Physical installed-upgrade testing remains separate. The older
`.preview` app and FileInfra install independently; there is no automatic private
file migration from either. Retain the older app if you still need its data.

Start shares app-private storage and creates an ongoing dataSync notification.
Tap an address to open the browser or copy it. Scan the LAN QR from another
device on the same Wi-Fi; it contains the public URL without an access key.
Home or switching apps retains an owned sharing session. Stop or notification
Stop cancels the listener and incomplete work. Task removal, force-stop, process
death, Android timeouts and battery policy can end sharing. Android15+ limits
dataSync duration; indefinite background operation is not promised.

Language and theme choices use the compact styled settings sheet. Default
Slate/Indigo surfaces and grouped cards are retained. Uploads and supported
management can use an optional key; deletion requires keyed authentication.
HTTP is unencrypted. SAF folders, local import and a local manager remain
pending. See [background sharing](android-background.md).

## Signature and platform verification

The **16,704,896-byte** final APK verifies with signature schemes v2/v3 and
retains every original unsigned archive entry. The certificate matches the
previous direct release and actual FileInfra0.5.16 ARM64 APK:

```text
e4db9054ff7070e4bee3387e928e1388facfec0526da10e4510282e9d26aed6a
```

Signing uses existing FileInfra Secrets in their owning repository; no keystore
is exported. Final identity, permissions, private dataSync service, sole ARM64
ABI, 37 resources / 1,121,271 bytes and 16KiB alignment pass inspection. See
[signing continuity](signing.md).

[Fresh Android CI](https://github.com/zocs/inout-next/actions/runs/50302308959)
builds and inspects all four ABI/channel candidates, then passes preview/direct
API36 x86_64 emulator suites. They cover compact action bounds, settings,
2,097,356-byte transfers, suffix ranges, collision protection, native copy/open,
browser/Home with Activity destruction, over30 seconds of status/Range sampling,
notification Stop, persistence and incomplete-upload cleanup. Emulator tests use
temporary certificates; the distributed ARM64 signature is verified separately.
Physical ARM64, minimum Android, actual16KiB operation, two-device Wi-Fi,
notification denial, installed upgrades and long-running battery behavior remain
open.

Intel macOS app/DMG builds, mounted resources, relocated window and native exit
code zero pass. iOS26.5/x86_64 builds, installs and passes three native tests
with no skips or expected failures. Both Apple apps match the 37-file /
1,121,267-byte local export. iOS remains foreground-only. Full macOS control
automation, physical Apple devices, scoped grants, signing and store acceptance
remain separate. See [Apple validation](apple-preview.md).

Default CLI/native port remains **5050**; occupied bindings advance by one
across at most20 consecutive ports. Use the successful displayed address.
