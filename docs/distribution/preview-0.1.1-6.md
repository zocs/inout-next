# inout 0.1.1 preview.6

[Download the prerelease](https://github.com/zocs/inout-next/releases/tag/v0.1.1-preview.6).

This preview fixes native startup for large shared folders on Unix systems, remembers
the selected folder and defaults desktop sharing to the local network so a valid
LAN address can produce a QR immediately. Secondary addresses remain folded and
can be selected as primary. Explicit local-only mode has no cross-device QR.

## File access and startup

Unix startup validates bounded public UI assets instead of walking every shared
file. Multiply linked public files are rejected; root overlap, symlinks, bounded
asset count/bytes/depth and safe publication remain enforced. Linux also validates bounded mount topology to reject file/directory bind aliases. Unreadable unrelated
files and deeply nested shared trees no longer prevent startup. Filesystem
initialization runs off the asynchronous runtime thread. Windows retains its
existing bounded shared-identity scan.

The native host remembers the selected path locally and opens the picker there
next time. It never starts automatically. Invalid or removed paths can be replaced.
Startup errors distinguish unavailable resources, permissions/isolation, scan
limits and bind failures.

Android offers paged native folder selection. Choosing external storage requests
All-files access on Android11+, or legacy storage permissions on older versions, including Android10 legacy-storage compatibility.
Allow access, return and choose the folder again. Starting rechecks access;
storage operations still use the Rust provider. The default app-private folder
remains usable without external permission. This is an experimental file-service
composition; SAF/cloud document providers and store permission acceptance are separate.

## Packages and validation

- macOS Intel DMG: local release build and resource/window/quit checks; unsigned
  and not notarized. Native debug sharing/HTTP were exercised separately and the
  user confirmed startup. Full desktop automation requires appropriate OS grants.
- iOS ARM64 unsigned app ZIP: local compilation and resource/linkage inspection.
  iOS26.5/x86_64 simulator passes three native-control cases covering transfers,
  keyed management and Stop. Physical-device signing/install remains open.
- Android ARM64 development-signed preview APK: package/resource/alignment inspection.
  API36/x86_64 emulator exercises permission requests, external directory selection,
  actual file HTTP access, Stop and path restoration. This development certificate
  is separate from preview.4 direct signing. Physical arm64/16KiB/background,
  installed upgrades and store clearance remain open.
- Android10 compatibility is configured in the manifest; API24–29 external-folder
  runtime and older WebViews remain separate checks. The API26 emulator's old
  Chromium69 WebView could not render this Next export.
- Linux x64 server ZIP for Ubuntu18.04: compiled with glibc2.27; highest required
  GLIBC symbol2.25. Actual HTTP/status/UI/file/Stop checks pass there. This is the
  independent service plus browser UI.
- Linux x64 Tauri DEB/AppImage: modern-host compilation/packaging. Ubuntu18.04
  lacks WebKitGTK4.1 by default; old-Linux desktop GUI/install is not validated.
- Windows x64: native compilation/tests and NSIS packaging on a Windows10 VM.
  CLI HTTP/UI/file checks are separate from GUI/installer/upgrade and offline
  WebView2 clearance. Actual Windows32bit remains a separate gate.

Final packages contain the same37 static resources (1,136,929 bytes). Android
packaging clears obsolete generated web resources before copying the indexed
export. Native resource checks and release builds are independent of mocked
browser IPC tests. Validation includes63 Rust core cases on macOS,41 native
cases (including14 host cases) on macOS,12 applicable host cases on Windows,
154 browser cases plus the new Android-folder/LAN-QR case,70 Python tooling
cases and Linux mount-table tests with real file/directory bind-mount rejection.

Attachments include SHA-256 checksums. Detailed build metadata remains local. Existing previews
retain their own packages/signing channels. No native application ID, upgrade UUID
or production signing identity changes.
