# Release policy

## Minimum package set

Every new release, including previews and framework trials, must contain applications for **Android, Windows, Linux and macOS** in that release. Missing any platform blocks publication. Older-release links, CLI packages and build-only evidence do not replace applications.

| Platform | Minimum artifact |
| --- | --- |
| Android | arm64-v8a APK with signing status |
| Windows | Separate x86/x64 portable applications |
| Linux | AppImage with explicit glibc/runtime requirements |
| macOS | Application package with declared architecture/signing status |

Historical partial releases remain available with their original scope and must not be presented as meeting the rule. A new renderer also needs usable platform adapters before adoption. Slint preview.4 and egui preview.5 provide separate complete platform sets; their target/device/signing limits remain explicit.

## Publication workflow

1. Freeze the source/version, resource export and stable native identity.
2. Build the full platform set sequentially, using resource-limited Docker where supported. Use Mac/Xcode for SDK builds when no Docker cross-toolchain exists; do not start a VM for routine builds.
3. Inspect architectures, resources, notices, runtime requirements and signatures. Run applicable interaction/transfer tests and state their scope.
4. Write release notes and SHA256SUMS for the exact distributed bytes. Keep detailed build metadata local; do not attach BUILD-INFO.json or include it in application archives.
5. Check every required platform artifact is present before publishing.
6. Verify remote sizes/digests and update public documents. Keep at most two project build-cache versions.

Compilation, runtime, installation/upgrades, device acceptance and signing/notarization are separate results. Never describe an unexecuted target as validated.

Development UI refinements must be labelled as unreleased until the complete platform set is rebuilt and inspected. Local tests and CI artifacts do not update existing release attachments or establish production-machine compatibility. Use GitHub Actions selectively for missing target checks; keep runs bounded and avoid redundant full-platform rebuilds.

Egui Windows packaging rejects the wrong PE architecture/subsystem or a missing Common Controls v6 manifest. Run scripts/verify_native_egui_windows.ps1 in an interactive Windows desktop with an isolated report path; record loader failure, graphics initialization, responsive window and idle close separately. A fixed loader with unavailable OpenGL is not successful GUI execution.

## Release-note structure

Use: purpose/status; changes; package table; launch steps; verified scope; known limitations. Put download decisions before development details. Link detailed guides instead of repeating logs or work chronology. CLI must be labelled as command-line/no-window; source/license archives must not appear as app downloads.

## Documentation boundaries

README contains product purpose, downloads, quick start, features, compatibility, development and license. Requirements define behavior/acceptance, architecture defines boundaries, platforms define support, roadmap contains future work and changelog records versions. Keep handoff, screenshots, raw logs and review plans ignored/local.
