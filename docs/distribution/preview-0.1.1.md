# inout 0.1.1 preview.1

[Download the prerelease](https://github.com/zocs/inout-next/releases/tag/v0.1.1-preview.1).
This preview updates desktop packages, themes and Apple source hosts. Native
installation names remain **Inout Next**; the application displays **inout**.

## Choose a package

| System | Release asset | Requirement |
| --- | --- | --- |
| Windows x64 | `inout-next-0.1.1-windows-x64-setup.exe` | WebView2; installer can download its bootstrapper |
| Windows x86 | `inout-next-0.1.1-windows-x86-setup.exe` | x86 WebView2; 32-bit Windows OS runtime unverified |
| Linux x64 | `inout-next-0.1.1-linux-x64.AppImage` | Modern Linux; built on Ubuntu 22.04 |
| Linux x64 | `inout-next-0.1.1-linux-x64.deb` | System WebKitGTK 4.1/GTK3 |
| macOS Intel | `inout-next-0.1.1-macos-x64.dmg` | Apple WebKit; signing/notarization unverified |
| macOS Apple Silicon | `inout-next-0.1.1-macos-arm64.dmg` | Target/package checks; installed runtime unverified |

Five `inout-next-0.1.1-<target>-server.zip` files contain the separate CLI and
static web manager for Linux x64, Windows x86/x64 and macOS Intel/ARM64. Extract
the entire archive and follow `QUICKSTART.txt`; no Node or Python is needed.
The Android arm64 APK is **unsigned**, for inspection, and cannot replace the
signed Android preview.2. No signed/installable iOS package is included.

## Sharing and checksums

Select a desktop folder or use iOS private app storage. Default port **5050**
advances across at most 20 consecutive occupied ports; use the actual displayed
address. Enable desktop LAN access explicitly. Supported uploads/management
can use an optional key; deletion requires keyed authentication. HTTP is
unencrypted. Stop cancels incomplete work; iOS foreground exit stops sharing
and returning requires manual Start.

`SHA256SUMS.txt` covers all 13 other attachments. Check with `sha256sum`,
`shasum -a 256`, or PowerShell `Get-FileHash`. The release contains five CLI
ZIPs, six desktop packages, an unsigned APK and `PREVIEW-README.txt`.

## Validation and limits

[Main CI 49863694274](https://github.com/zocs/inout-next/actions/runs/49863694274)
passes Linux, Android arm64, Windows x86/x64 and macOS ARM64/Intel stages. Its
iOS arm64 job could not acquire a hosted runner and executed no tests.
[Isolated iOS CI 49889938701](https://github.com/zocs/inout-next/actions/runs/49889938701)
passes on Intel, requiring matching production source and reusing the tested
export. The iOS 18.6 x86_64 iPhone 16 Pro simulator passes three native cases,
with no skipped or expected failures. This is separate from physical-device
or ARM64 iPhone execution.

Downloaded server ZIPs and both DMGs match the CI's 36-file / 1,086,393-byte
export and expected identity/architecture. Windows installer identity/GUI PE
checks pass. The unsigned APK matches version 0.1.1/code 100002, sole arm64 ABI,
resources and native alignment. The downloaded Intel app passes relocated
window/native quit; its CLI ZIP passes an 8 MiB transfer from a temporary folder.

Earlier local CLI endurance completed 362 cycles over 5 hours 3 minutes with
zero failures and 7,566,524,416 verified payload bytes, exercising repeated
startup/transfer/shutdown. It is not continuous peak load. iOS endurance passed
69 cases before simulator control/focus failures; no five-hour iOS pass exists.

Full macOS picker/manager automation needs system Automation Mode authorization.
Physical devices, minimum OS, Wi-Fi/IPv6, CJK composing input, VoiceOver, scoped
documents, installed upgrades, signing/notarization and store acceptance remain
separate. See the [Apple guide](apple-preview.md), [platform matrix](../platforms.md)
and [store requirements](store-readiness.md).
