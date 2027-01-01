# Working on inout-next

This is an independent Rust file service, Vite + React static HTTP manager and native client evaluation. The current UI work prioritizes egui with Apple Human Interface Guidelines. Slint preview.4 remains a historical comparison and its interface work is paused. Existing Tauri desktop/Android packages remain transitional previews. Use FileInfra and the archived inout-tauri as experience and protocol references without introducing a WebView2 dependency. The new implementation has no dufs dependency or copied dufs server.

## Boundaries

- Every new release, including previews and framework trials, must include Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS application packages in the same release. Missing any platform blocks publication. A link to an older release, a CLI archive, a simulator app or compilation-only evidence does not replace a missing application package. Preserve historical releases and label their original scope; this rule applies to future publication.
- Windows releases require separate x86/x64 portable packages, Linux requires an AppImage, Android requires arm64-v8a, macOS requires declared Intel and Apple Silicon architectures (separate packages or an inspected universal app), and iOS requires an ARM64 device application with an unsigned IPA with self-signing installation instructions. Build sequentially in resource-limited Docker where supported; retain at most two project build-cache versions. Record compilation, execution, installation and signing separately.
- GitHub Actions quota is limited. Validate initially locally, accumulate a coherent batch of commits before pushing, and use CI selectively for target gaps. Avoid per-commit pushes, duplicate full-platform runs and blind retries.
- Before starting an iOS simulator, inspect RAM, memory pressure, swap and running VM/build workloads on both this machine and host-build. Recheck immediately before launch; serialize simulator/build work and defer when headroom is insufficient or pressure is worsening. Preserve capacity for desktop/terminal; do not stop unrelated workloads without authorization.
- Keep public documentation structured around usage and current contracts. README covers purpose, downloads, quick start, features, compatibility, development and license. Release notes cover changes, packages, usage, verification and known limits; exclude internal chronology and conversational commentary.
- Do not publish BUILD-INFO.json as a release attachment or include it in application archives. Keep detailed build metadata local; public release notes contain concise verification scope and SHA256SUMS.txt covers distributed files only.

- Keep product branding in `product.json` and stable native installation values in `config/native-identity.json`. Internal package/module identifiers stay independent of the displayed name. Display-name changes must preserve native package/resource/install/upgrade identifiers and must not silently change application IDs or signing identity.
- Keep filesystem operations behind the storage interface; HTTP modules and the UI must not open host paths directly.
- Register feature modules through their manifests/interfaces. A disabled module must have no active API routes and must not appear as an available UI action.
- Server-side authorization, permissions, root containment, safe publication and transfer limits are required for every applicable API. UI visibility is not authorization.
- Prefer small modules with explicit contracts and real integration tests. Record platform limits; do not label a cross-compilation or source review as target-device validation.
- Keep credentials, binaries, caches and screenshots out of git. Screenshot inspection is allowed for visual review; also verify the web UI through actual interaction, accessibility and DOM/layout inspection. Store visual evidence under ignored local paths.

## Documentation after every major update

Update affected public product documents before completion: `README.md`, `README_zh.md`, `docs/requirements.md`, `ROADMAP.md`, `docs/architecture.md`, `docs/branding.md`, `docs/modules.md`, `docs/platforms.md`, `CHANGELOG.md` and distribution/design guidance. Record what actually builds/runs and distinguish target compilation from installation/device/signing clearance.

Keep handoff, execution plans, full review reports, detailed validation/debug evidence and design-tool sidecars local under their ignored paths. Preserve original records locally; never force-add them or embed their machine paths, process/session details, raw logs or internal chronology into public documents. Public documentation contains usage, contracts, architecture, current limitations, roadmap and concise measured facts.

Update `docs/handoff.md` through targeted patches only. Never replace it with shell redirection, sed, awk or Python whole-file writes. Include current commits, remaining tasks, exact verification results and known limitations so another session can continue without repeating completed work.

## iOS distribution clarification

User authorizes simulator validation and unsigned ARM64 device IPA release with explicit Sideloadly or AltStore self-signing instructions. A simulator application is not a device IPA. Record physical installation/signing as unverified; the transitional iOS host may be distributed alongside egui desktop/Android with its distinct scope.
