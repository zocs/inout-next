# Release policy

## Minimum package set

Every new release, including previews and framework trials, must contain applications for **Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS** in that release. Missing any platform blocks publication. Older-release links, CLI packages and build-only evidence do not replace applications.

| Platform | Minimum artifact |
| --- | --- |
| Android | arm64-v8a APK with signing status |
| Windows | Separate x86/x64 portable applications |
| Linux | AppImage with explicit glibc/runtime requirements |
| macOS Intel | x86_64 application package with signing/notarization status |
| macOS Apple Silicon | ARM64 application package with signing/notarization status |
| iOS | ARM64 device IPA, unsigned with explicit self-signing installation instructions |

Historical releases remain available with their original scope. Slint preview.4 and egui preview.5/preview.6 provide their historical four-platform sets; none establishes the new iOS device-package requirement. A new renderer also needs usable platform adapters before adoption.

## Publication workflow

Validate initially locally and accumulate a coherent batch of commits before pushing. Reserve limited GitHub Actions minutes for remaining target gaps; avoid per-commit pushes, duplicate full-platform runs and blind retries. Before iOS simulator use, inspect RAM, memory pressure, swap and existing workloads on both local Mac and build host. Recheck immediately before launch, serialize simulator/build work and defer when headroom is insufficient or pressure is worsening.

1. Freeze the source/version, resource export and stable native identity.
2. Build the full platform set sequentially, using resource-limited Docker where supported. Use Mac/Xcode for SDK builds when no Docker cross-toolchain exists; do not start a VM for routine builds.
3. Inspect architectures, resources, notices, runtime requirements and signatures. Run applicable interaction/transfer tests and state their scope.
4. Write release notes and SHA256SUMS for the exact distributed bytes. Keep detailed build metadata local; do not attach BUILD-INFO.json or include it in application archives.
5. Check every required platform artifact is present before publishing.
6. Verify remote sizes/digests and update public documents. Keep at most two project build-cache versions.

Compilation, runtime, installation/upgrades, device acceptance and signing/notarization are separate results. Never describe an unexecuted target as validated.

Clean only confirmed obsolete project compilation caches after checking active build processes. Preserve reusable caches, release packages, sources, toolchains and original validation evidence. Inspect local and build-host storage separately; do not boot a VM solely for cleanup or alter its disks/snapshots. Guest file deletion does not establish reclaimed host virtual-disk space.

Development UI refinements must be labelled as unreleased until the complete platform set is rebuilt and inspected. Local tests and CI artifacts do not update existing release attachments or establish production-machine compatibility. Use GitHub Actions selectively for missing target checks; keep runs bounded and avoid redundant full-platform rebuilds.

Egui Windows packaging rejects the wrong PE architecture/subsystem or a missing Common Controls v6 manifest. Run scripts/verify_native_egui_windows.ps1 in an interactive Windows desktop with an isolated report path; record loader failure, graphics initialization, responsive window and idle close separately. A fixed loader with unavailable OpenGL is not successful GUI execution.

## Release-note structure

Use GitHub's tag archives for application source; do not upload a separate application source tarball. Retain local source/export records. AppImage runtime corresponding source and required license material remain separate distribution obligations. SHA256SUMS covers distributed attachments only.

Windows egui CI caches dependencies and debug compilation by toolchain/profile/product version and lockfile. Debug symbols and incremental state are disabled for CI; tests, strict Clippy and PE inspection remain required. In measured runs, the job took321s before optimization,246s with a cold cache and106s with a cache hit (about436MiB restored). These are CI timings, not release-build or target-device measurements. Keep at most two product cache versions and avoid commit-specific cache keys.

Use future tags vMAJOR.MINOR.PATCH-alpha.N, -beta.N, -rc.N, then the stable version. Alpha marks active development; beta has the intended feature set; rc is the final candidate. All channels still require the complete package set. Preserve historical preview tags and package scope. An explicitly authorized attachment correction must preserve original local records, update distributed checksums, disclose certificate/upgrade consequences and verify every retained remote asset. Alpha.1’s Android signing correction follows this rule. Release titles start with the version and a short edition/status; notes put changes, download links, installation, verification/limits and CI note in that order. Separate app downloads, headless CLI, unsigned iOS developer artifacts and source/checksum files.

Use: purpose/status; changes; package table; launch steps; verified scope; known limitations. Put download decisions before development details. Link detailed guides instead of repeating logs or work chronology. CLI must be labelled as command-line/no-window; source/license archives must not appear as app downloads.

## Documentation boundaries

README contains product purpose, downloads, quick start, features, compatibility, development and license. Requirements define behavior/acceptance, architecture defines boundaries, platforms define support, roadmap contains future work and changelog records versions. Keep handoff, screenshots, raw logs and review plans ignored/local.

A universal macOS application may cover both desktop architectures after inspection. Simulator packages do not replace an ARM64 device IPA. An unsigned IPA is accepted with explicit self-signing instructions. Egui has no iOS adapter. The transitional iOS host can supply the required unsigned device IPA, with its foreground/private-storage scope stated explicitly. Historical releases retain their original scope.
