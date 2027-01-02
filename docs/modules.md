# Modules and interfaces

## Contracts

Native preview branches share host-only selected-file Start commands, bounded access snapshots and revision-checked shared text. Selected files remain read-only and exclude siblings. Shared text follows module availability, interruption guards and Stop cleanup; no new guest history route is added.

- Domain manifests declare identifiers, dependencies and capabilities.
- Storage providers own user-file access, containment, staging and publication.
- HTTP modules enforce authorization/permissions/limits on every applicable route.
- UI actions follow mounted modules and capabilities; hiding is not authorization.
- Host sessions own lifecycle and policies independently of the renderer.

Disabled modules have no mounted routes or available UI actions. Mounted availability stays fixed for a listener; checked live permission updates change admissions without replacing it.

Native Windows dialog dependencies belong to application resources: Common Controls v6 must be activated by the embedded manifest before TaskDialogIndirect can load. This packaging requirement does not enable service modules or change their authorization.

## Features

| Feature | Contract |
| --- | --- |
| Files | Authorized list/download, ranges and bounded streaming within root |
| Uploads | Independent permission, staging and exclusive publication |
| Management | Provider-supported creation/copy/move/rename/delete; deletion requires a key |
| Previews | Authorized bounded content reads; unsupported formats offer download |
| Tools | Opt-in session text and local QR; no automatic system clipboard access |
| Host observations | Bounded private access/transfer records; no public history API |
| Diagnostics | Explicit local activation and owned loopback probes |
| Native preferences | Validated drafts/selection, without persisted keys |

Tools text GET/PUT /api/v1/tools/text requires the module, shared session authority, valid origin and expected revision. Text is at most32KiB and clears at Stop. QR generation bounds each input to1KiB/eight rows. The tools listener exposes no file routes.

The alpha.1 egui client defaults its tools-page setting to enabled and remembers explicit disablement. CLI and Tauri retain their own defaults. Browser Tools navigation belongs below Shared folder in the shared rail, follows actual service ports and disappears when the module is disabled; the tools-only listener offers the advertised file-listener link without exposing file APIs locally.

PDF preview loads at most32MiB in a local worker. HTML/SVG stay attachments; Office/archive/HEIC are unavailable. Image/media codecs depend on the browser.

## Client coverage

The browser tools panel retains drafts during local sidebar switches and pauses text polling while hidden. Native settings persistence deduplicates identical failed attempts and supports explicit retry without persisting access keys.

Tauri supplies tools enablement, selected-file mode, tray/mobile lifecycle and host activity. Selected-file mode is read-only and mounts no upload/manage routes. Both native preview branches add file selection, tools text, access records, Android directory/file selection, foreground notification ownership and persisted language/theme/folder/port preferences. Trial clients do not advertise missing tools, selected-file or background actions.

Android external-path grants adapt the filesystem provider, not SAF URIs. iOS scoped documents and archives/editor/search remain future modules. No dynamic third-party plugin ABI is promised.

The iOS release requirement does not imply an implemented egui adapter. Tauri iOS shares private storage in the foreground and stops outside the foreground. Alpha.1 distributes its unsigned ARM64 IPA with self-signing instructions. Egui input/rendering, scoped selection, publisher signing and physical-device acceptance remain separate work; simulator evidence does not replace the IPA or establish installed runtime.

See [API](../contracts/api-v1.md), [architecture](architecture.md), [requirements](requirements.md) and [roadmap](../ROADMAP.md).

Native picker enumeration is a private host/storage contract, with100 rows per page and a100000-entry scan ceiling. It does not expose an ambient HTTP browse route. Android dialogs display provider metadata; host admission revalidates selected paths. Native Quick Settings tiles stop active sharing or open explicit setup when inactive.

Egui Activity presents private transfer/access observations outside Share. Browser/clipboard/QR icons perform the same enabled-module actions; tools navigation exists only during an enabled tools session. Desktop closing preferences offer Ask, Background or Exit; actual lifecycle changes still pass through the retained host.

Egui quick-folder controls only update the selection draft; actual Start still validates through host/storage admission. QR expansion and action placement do not enable disabled modules or bypass permissions.
