# Package size and runtime

## Historical native trial measurements

| Edition/target | Compressed size | Runtime scope |
| --- | --- | --- |
| Slint Windows x86/x64 | 7.47/7.57 MiB | No WebView2; exact Windows execution open |
| Slint Ubuntu18 AppImage | 10.33 MiB | GLIBC2.27; matching-container extraction-mode transfers |
| egui Windows x86/x64 | 4.37/4.39 MiB | No WebView2; Glow/OpenGL, exact Windows execution open |
| egui modern Linux x64 | 6.33 MiB | GLIBC2.39; Xvfb/Mesa interaction |
| egui macOS x64/ARM64 | 4.68/4.25 MiB | System frameworks; Intel window launch/quit, ARM64 build-only |

These figures describe earlier comparison packages. Use [alpha.1 downloads](0.1.2-alpha.1.md) and its checksums for current files.

Release package tables record sizes; SHA256SUMS.txt records distributed file digests. Detailed build metadata remains local. Different feature/font/renderer coverage prevents using sizes as a matched toolkit performance benchmark. A full fixed WebView2 bundle would add hundreds of MiB and is excluded.

## Service bounds

Downloads use bounded128KiB buffers; uploads use64KiB chunks. User-file blocking work and ancestor reservations remain owned until completion/cancellation cleanup. Public snapshots are bounded to10,000 files/128MiB; compression variants share a bounded budget.

Default upload ceiling is1TiB, configurable in CLI. Disk/filesystem limits still apply. A3GiB integrity/range/clean-stop probe passed with Linux server RSS growth about2.4MiB. This is not70+GiB endurance, two-device throughput or crash resume.

## Runtime dependencies

Tauri Windows needs installed WebView2; static CRT does not remove it. Native trials use system graphics/fonts/dialog/clipboard services. Modern Linux artifacts and legacy Ubuntu18 packages are distinct. macOS packages are not notarized. Alpha.1’s Android certificate matches FileInfra; older previews retain historical signing. The unsigned iOS IPA requires self-signing. Installation and signing continuity have explicit limits.

## Measurement rules

Match source/export, hardware, OS, filesystem, network, renderer and workload before attributing changes to a framework. Measure presented frames, input latency, idle/RSS and energy on real targets. Compilation, container interaction and physical-device acceptance are different results.

Historical CI/source measurements retain their named scope in historical guides; they do not establish current device acceptance. Detailed logs stay local. See [platforms](../platforms.md), [performance guidance](performance-testing.md) and [framework evaluation](../native-gui.md).

## Windows fallback and input CI packages

Slint enables a software-renderer fallback. Historical Windows renderer/input checks are separate from exact current package execution and physical IME/accessibility validation.

## Embedded source CI packages

Historical Slint packages establish their recorded compilation/resource checks only. Current trial feature/package scope is in the release guides.
