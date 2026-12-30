# Requirements

Minimum supported platforms are Android, Windows, Linux and macOS. A candidate renderer must satisfy all four before adoption. The egui macOS trial supplies x64/arm64 application ZIPs; Android remains the separately validated Tauri preview until a candidate mobile adapter exists.

The [egui comparison](distribution/0.1.2-preview.3.md) is a focused desktop trial. Keep independent permission authority, root containment, safe publication and Stop ownership identical across renderers. English/session-only setup and absent tools/tray/mobile/selected-file features must remain explicit; no production adoption or performance equivalence is claimed.

## Native compatibility trial scope

Preview.2 supplies WebView-free Slint Windows x86/x64 ZIPs and a separate Ubuntu 18.04/glibc 2.27 AppImage. Keep modern Tauri packages available and identify the alternate interface and missing Tauri workflows. Package size and offline dependencies are acceptance criteria; a full fixed WebView2 bundle is excluded. egui/eframe joins active Fluent desktop comparison without changing service/storage authorization contracts or declaring a replacement framework.

## 0.1.2 preview behavior

Native mobile navigation stays at the bottom, while desktop uses compact top tabs. Native Home groups directory/file selection, service controls, addresses/QR and access settings; Settings contains language, theme, background behavior and one-line About. First launch chooses an existing system Downloads directory without starting sharing; saved explicit folders win. System-resolved shortcuts include Downloads, Pictures, Documents/Desktop and Android DCIM when available. Desktop selected-file sharing is flat and read-only, rejects duplicate names and exposes no siblings. Selected-file lists are session-only.

Every address has an independent QR action, with explicit primary selection and folded secondary addresses. Native access/transfer history is bounded and available only to the host. Device counts mean observed visitors, not current TCP presence. Served downloads mean bytes sent by the server, not recipient-side saving.

Optional tools provide shared text and local QR generation. Disabled tools have no API or UI action. Text is bounded to 32 KiB, guarded by session authentication, same-origin mutation checks and expected revisions, and discarded at Stop. The default streamed upload policy is 1 TiB, configurable in CLI. Filesystem and free-space limits still apply. Windows GUI portable and Linux AppImage packaging retain separate compilation, native runtime, installation and signing scopes.

[0.1.1](distribution/0.1.1.md) is the first regular service/browser release. Tauri remains the transitional native host; Slint is an opt-in desktop trial, with egui/eframe as an active comparison. The service is independent Rust code with no dufs dependency or copied server.

## Product behavior

One device shares an existing selected directory. Another device uses a modern browser to browse, download, upload or manage files according to server policy. Start, Stop, active address, root and errors stay clear; secondary setup guidance belongs in accessible disclosures. Native selection is remembered without auto-start. LAN sharing is the native default, the actual port is reported and consecutive-port fallback is bounded to 20 attempts on address-in-use errors.

Primary QR/address appears before secondary actions. Addresses fold, explicit primary selection remains stable within a running session, and enlargement restores focus when closed. Address selection changes presentation, not the listener. Reduced-motion startup releases ready controls immediately without artificial delays. English, Simplified Chinese, Traditional Chinese and four themes preserve task state.

## Security and storage

All applicable APIs enforce authentication, independent permissions, provider/root containment, safe publication and transfer limits. UI visibility is not authorization. Disabled modules mount no routes and expose no available action. Deletion requires a configured access key. Authentication does not provide transport encryption; HTTP sharing belongs on a trusted network.

Only storage/provider contracts open user host paths. Uploads and copies stage before collision-safe publication; cancellation retains underlying operation ownership and ancestor reservations until work completes. Public resources are isolated snapshots. Unix startup avoids unrelated shared-tree scans; Linux/Android compare live capability mount origins and reject unprovable publication. Windows retains bounded identity enumeration. Symlinks and public hard-link aliases are rejected.

## Browser manager

Vite prerenders React and hydrates the same tree into static index.html/_next resources. Production uses Rust HTTP, with no Node request server. Listings and mutation/upload receipts are validated against requested paths and required metadata. Uncertain replies expose retry/refresh; receiving bytes does not by itself prove publication. Queues continue after a transfer setup failure and release canceled entries when cleared.

Previews use the authorized content API, declared MIME/size limits and supported bounded text/image/media formats. Management dialogs, long-page return-to-top, errors and recovery preserve deliberately chosen keyboard focus. Preview, diagnostics and other optional modules follow their registration/capability boundaries.

## Native compositions

Desktop chooses a folder and may open an isolated loopback manager. The picker opens at the previous directory; runtime work uses blocking workers when needed. Android validates and fixes its private public-resource snapshot before external selection, requests version-aware file access after user selection, and checks grants before Start. Its foreground service owns sharing across Home, with notification Stop and timeout cleanup. iOS shares private storage only in the foreground; interruption stops and return requires explicit Start.

The renderer-free share-host controller owns settings, sessions, policies, endpoints and diagnostics. Slint offers independent live permissions, native presentation and protected key clipboard behavior. Renderer adoption requires platform, input/accessibility, licensing/distribution and measured performance gates.

## Compatibility and release

Build and test the exact source/export/package set. Keep branding in product.json and stable install/resource/upgrade values in config/native-identity.json. Display changes preserve native IDs and signing channels. Keep credentials, artifacts and detailed evidence out of Git.

Record target compilation separately from execution, installation/upgrades, minimum OS, signing, physical devices and stores. Ubuntu18.04/glibc2.27 applies to the server, not the default WebKitGTK desktop environment. See [platforms](platforms.md), [release guidance](distribution/0.1.1.md), [privacy](distribution/privacy-data-inventory.md) and [roadmap](../ROADMAP.md).
