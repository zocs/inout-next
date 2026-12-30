# Package size and runtime

macOS egui x64/arm64 application ZIPs are 4,903,586/4,453,178 bytes (4.68/4.25 MiB). They link system frameworks and embed no browser engine. Intel window launch/quit and ARM64 compilation remain different verification scopes; signing/notarization and full macOS controls are open.

The egui/eframe preview.3 trial embeds the same static manager without a browser engine. Windows x86/x64 ZIPs are 4,582,679/4,603,859 bytes (4.37/4.39 MiB); modern Linux x64 is 6,640,957 bytes (6.33 MiB). Its Linux build references GLIBC_2.39 and is separate from the Slint Ubuntu18 AppImage. Different UI features, fonts and renderers prevent using these sizes alone as a matched toolkit performance result.

## Preview.2 native compatibility packages

Windows Slint x86/x64 ZIPs are 7,837,516/7,939,869 bytes (7.47/7.57 MiB), without WebView2. The separate Ubuntu 18.04-built native AppImage is about 10.33 MiB; final bytes are in BUILD-INFO.json. Static HTTP resources are embedded in the native executable, while browsers on receiving devices render them. A full fixed WebView2 bundle would add hundreds of MiB and is excluded. These Slint packages use a different interface and do not establish a matched Tauri/egui performance comparison. See [scope and dependencies](0.1.2-preview.2.md).

[0.1.1](0.1.1.md) records measured artifacts and runtime separately from installation, signing and target-device acceptance. Package bytes/digests are listed in the release assets and BUILD-INFO.json.

## Local Vite browser build

The current static export has7 files/403,602 bytes. Vite prerenders React metadata/startup and preserves index.html/_next. Native host/diagnostics code loads separately; ordinary HTTP managers do not acquire native IPC. This export includes current features and is not a matched performance comparison with historical Next-built previews.

## Service bounds and runtime

Default downloads use bounded128KiB streaming. User-file I/O retains owned blocking jobs through cancellation, with64KiB upload chunks and active ancestor reservations. Public snapshots enforce10,000 files/128MiB bounds; optional gzip/deflate representations share a bounded resource budget. Native diagnostics are temporary and local, not a public runtime tuning API.

Local macOS/Linux release CLI probes verify128MiB upload/full-download/suffix hashes and clean SIGINT Stop. The Ubuntu18.04/glibc2.27 container probe verifies8MiB transfer/range, static UI and clean SIGINT, with highest linked GLIBC_2.25. These are loopback/controlled-disk measurements, not physical LAN throughput, sustained peak load, frames or energy.

## Packaging limits

Modern Linux DEB/AppImage requirements are inspected against their builder; the Ubuntu18 server is separate from the unsupported default18.04 WebKitGTK4.1 GUI environment. Windows release targets use static CRT linkage while WebView2/offline and installed-upgrade gates remain separate. Direct macOS DMGs are not notarized. Android development signatures and unsigned iOS archives retain their explicit scopes.

## Local storage I/O

Provider and router initialization use blocking workers. Started disk jobs cannot be interrupted inside a kernel syscall; cancellation joins ownership and cleans unpublished stages before releasing reservations. Slow kernels/disks can delay cleanup. Persisted resume/crash recovery is not implemented.

Android fixes a provider-validated private resource snapshot before external selection, avoiding cross-device FUSE public-resource lookup without relaxing general isolation. Generic directory-backed public resources reject unprovable layered mount origins.

## Performance acceptance

Match source/export, hardware, OS, filesystem, network, browser/renderer, workload and sampling before attributing changes to a toolkit or optimization. Measure presented frames/input, idle/RSS, energy and relocated-package behavior on real targets. Historical theme/scroll/core comparisons remain separate checkpoints; full logs and review/debug records stay local.

See [platforms](../platforms.md), [performance guidance](performance-testing.md), [native evaluation](../native-gui.md) and [architecture](../architecture.md).

## Local public resource delivery

Public bundles cache bounded gzip/deflate variants and conditional validators.
Current export facts are recorded above; historical compression measurements
belong to their named source checkpoints and are not target-device benchmarks.

## Embedded source CI packages

Historical Slint CI packages establish their named compilation/resource checks.
They do not replace current release packages or establish renderer adoption.
See [native evaluation](../native-gui.md) and [CI scope](../platforms.md#ci).

## Windows fallback and input CI packages

The Slint trial retains its software-renderer fallback and native locale/theme
actions. Historical package/input checks remain distinct from current physical
input, real32-bit OS, installed/offline and display-performance acceptance.

## Local native clipboard correction

Slint protects masked/shown key Copy/Cut/PRIMARY while retaining ordinary input.
Testing-backend checks do not establish all target-device clipboard/IME behavior.
