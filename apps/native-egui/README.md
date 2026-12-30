# egui desktop comparison

macOS x64/arm64 ZIPs contain Inout Next.app with the stable native identity,
product display name, icon and licences. Intel window launch/quit is verified
on a modern Mac; sharing controls, macOS11 execution and ARM64 execution remain
open. Bundles are unsigned and not notarized. Keep the trial separate from an
installed Tauri edition. Android/Windows/Linux/macOS are the minimum adoption
scope; Android native application/storage/lifecycle/input adaptation is absent.

This opt-in egui/eframe 0.38.1 client evaluates Fluent desktop presentation with
the existing Rust file service. It embeds the static receiving-browser manager,
uses native widgets and does not need WebView2. It is a prototype, not a renderer
adoption decision or a replacement for the Tauri/Slint packages.

Home provides folder entry and a system folder dialog, detected common folders,
independent upload/manage/rename/delete flags, an optional masked key and explicit
Start/Stop. Running sharing shows a preferred address, QR, Copy and expandable
other addresses with separate QR actions. Live Apply uses the server's permission
revision. Stop/close requires confirmation before interrupting active sharing.
Current-session transfer receipts are bounded. Published means saved on the
sharing computer; Served means sent by the server, not saved by the recipient.

Settings contains appearance, the next-start file port and About. The prototype
is English-only and does not persist settings or keys. Tools, tray/background,
selected-file sharing, full access history and mobile adapters are not exposed.
Keyboard/IME/screen-reader/physical-device and installed-upgrade checks remain
separate from target compilation and container interaction.

The first layout uses Fluent 2 hierarchy, compact Home/Settings tabs, quiet
surfaces, a blue primary action, system fonts and visible focus. It does not
claim Fluent component certification. Glow is the selected renderer; OpenGL
and the desktop's font/clipboard/dialog services are system dependencies.
There is no Slint software-renderer fallback in this egui composition.

Build the complete apps/web export first, then build with
cargo build --manifest-path apps/native-egui/Cargo.toml --release --locked.
Use resource-limited Docker builds in the project's queued build workflow.
Extract the complete trial ZIP and run share-native-egui or share-native-egui.exe.
No Node/Python/browser engine is required to run the application.

The trial temporarily imports only renderer-free bridge/resource/folder/QR
support from share-native-slint with default features disabled. Slint toolkit
crates are absent from the resolved egui graph. A future maintained comparison
should move this support behind a renderer-independent module. The host and
storage interfaces continue to enforce authorization, containment, transfer
limits and safe publication; the view does not open user file paths.

Default file port is7100; port fallback is bounded. HTTP does not encrypt files
or access keys. Starting is explicit; deletion requires configured-key
authentication. Retain [notices](THIRD_PARTY.md) and the supplied licences.
