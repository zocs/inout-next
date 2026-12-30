# Modules and interfaces

The macOS egui packages expose the same core trial actions as the Windows/Linux egui client. No Android native egui adapter is available yet; toolkit target support does not activate storage grants, background ownership or mobile UI actions.

The egui trial exposes folder sharing and independent permissions through the existing session interface. Tools enablement, selected-file sharing and full access history are absent from this trial UI. Feature availability and server authorization stay independent; renderer choice does not mount new routes.

The preview.2 Slint compatibility trial uses the existing host modules and authorization. Its setup exposes folder sharing, independent permissions and diagnostics; it does not expose Tauri selected-file sharing or tools enablement. A module available elsewhere must not be advertised as a usable trial action. Framework comparison must preserve the same manifest/storage/service contracts.

## Optional tools and host observations

ToolsModule (tools, no file-module dependency) registers GET/PUT /api/v1/tools/text only when enabled. The React tools manifest supplies an available toolbar action; /?view=tools opens the tools workspace only when the authenticated context lists tools. Native service setup explicitly enables shared clipboard/tools and shows the tools URL beside the primary connection. The module shares session authentication, validates mutation origins, limits UTF-8 text to 32 KiB and rejects stale revisions. QR text is generated locally, bounded to 1 KiB per code and eight rows, with square/rounded/dot styles, colors and SVG export. Shared text is cleared at Stop.

Common-folder/file-selection, host activity, tray preference and native text commands are restricted to the main window. Host activity has no HTTP route. Selected-file mode mounts no upload/manage module. File-management visibility and server permissions retain independent enforcement.

The [0.1.1 release](distribution/0.1.1.md) keeps feature availability independent of access policy. Register features through manifests and interfaces; disabled modules have no mounted API and no available UI action.

## Contracts

- Domain manifests declare stable identifiers, dependencies and supported capabilities.
- Storage providers implement listing, reads, writes, publication and resource isolation behind the FileStore contract. HTTP/UI never open user host paths directly.
- HTTP modules mount routes against shared authentication, policy, storage and transfer state. Every applicable route enforces permission, containment and limits.
- React feature registry/slots follow server availability and permissions. UI hiding is not authorization.
- Renderer-free host/controller/session own lifecycle, policies and diagnostics independently of Tauri or Slint.

## Current features

| Feature | Behavior and boundary |
| --- | --- |
| Files | Browse/download/list within the provider root; authorization, ranges and streaming |
| Uploads | Bounded streaming, staging and exclusive publication; independent upload permission |
| Management | Directory creation/copy/move/rename/delete according to provider and independent policy; delete requires a key |
| Browser preview | Registered bounded text/image/media display using the authorized content API; unsupported/large content offers download |
| Diagnostics | Explicit local native activation and owned loopback probes; unavailable to remote manager |
| Sharing presentation | Actual addresses/primary QR, explicit selection, folded secondary addresses, keyboard enlargement |
| Native preferences | Validated presentation/sharing drafts and last-folder selection; no persisted access key |

Mounted-module availability stays fixed for a listener. Slint live Apply changes revision-checked admission permissions without replacing the listener or key. Previously admitted work retains its policy. Tauri preserves its existing start-time settings and stop/restart flow.

Blocking provider jobs retain ownership and active upload ancestors through cancellation. Compressed public-resource variants are immutable bundle data, not a new user-file provider. Transfer observations are bounded process-local records; durable resume, crash recovery and public history require separate protocols.

Android external-path grants adapt the filesystem provider; they are not SAF URI support. Android's provider-validated private resource snapshot becomes an immutable WebBundle before any external root choice, so user-file mounts never become the public UI source. iOS scoped documents, alternate providers, archives, editor and search remain roadmap modules. No dynamic third-party plugin ABI is promised. See [API](../contracts/api-v1.md), [architecture](architecture.md), [privacy](distribution/privacy-data-inventory.md) and [roadmap](../ROADMAP.md).

PDF preview loads at most32MiB through the authenticated content API and renders
pages in a local PDF.js worker/canvas. Script evaluation/XFA/external resource
loading is not used. Large/corrupt/password-protected files retain download
recovery. HTML/SVG remain attachments; office/archive/HEIC preview is unavailable.
Image and media decoding depends on the receiving browser's installed codecs.
