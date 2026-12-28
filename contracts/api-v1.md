# API v1 contract

Prefix: `/api/v1`. JSON strings are UTF-8. Paths are validated root-relative strings; `""` denotes root for listing only. Query encoding is decoded once. Responses never contain the absolute shared root.

## Models

`Product`: `{name, slug, description, version, application_id, repository}`.

`Entry`: `{name: string, path: string, kind: "file" | "directory", size: number | null, modified: number | null}`. Modified time is UNIX seconds. Directory size is null, not an invented byte count.

`Permissions`: `{list: boolean, download: boolean, upload: boolean, manage: boolean, rename: boolean, delete: boolean}`. General `manage` permits directory creation, move and copy. Rename is separately permissioned and stays within the same parent; deletion is independently permissioned and requires authenticated keyed admission. Rename/delete are additive fields; older server responses without them retain manage-based browser presentation behavior.

`Error`: `{error: {code: string, message: string}}`. Codes include `unauthorized`, `forbidden`, `invalid_path`, `not_found`, `target_exists`, `too_large`, `not_empty`, `unsupported`, `invalid_range`, `conflict`, `io_error`.

HTTP/1.x errors for requests with a potentially unread body include
`Connection: close`. An early rejected upload does not drain untrusted data;
the client must use a fresh connection for its next operation. HTTP/2 responses
omit this connection-specific header. Error statuses and JSON models reflect
the admission or storage result.
The browser validates required Product/status/context and Entry/listing/mutation-result field shapes before consuming successful replies. Product fields, names/paths and module IDs must be strings; required permissions/capabilities must be booleans; upload limits and non-null entry sizes/timestamps must be finite and nonnegative. Listing replies must echo the requested folder path; each entry has a nonempty name without `/` and a path equal to that folder joined with its name. A mismatch follows folder recovery instead of exposing actionable rows. Unknown additive fields and omitted optional rename/delete/inline-preview flags remain accepted. Invalid JSON responses use local `unreadable_response` recovery. mkdir/operation entry results must match the exact requested destination path and its basename. A 201 upload entry must match the requested path/name, have kind `file` and report either `size=null` or the selected File size. An invalid or mismatched upload entry uses `invalid_response` without marking Saved; this metadata check is not a content checksum. These are client errors, not new server codes or authorization/path-containment checks; an invalid receipt does not prove the operation was not performed or the file was unpublished.

## Endpoints

| Endpoint | Request / response |
| --- | --- |
| `GET /status` | Public `{product, auth_required, policy_revision}` |
| `GET /context` | Authorized `{product, root_label, modules: string[], permissions, policy_revision, auth_required, capabilities: {file_move: boolean, directory_move: boolean, directory_copy: boolean, inline_preview: boolean}, limits: {max_upload_bytes}}` |
| `POST /session` | JSON `{key}`; 204 and HttpOnly SameSite=Strict cookie after verification |
| `DELETE /session` | 204, revoke session and clear cookie |
| `GET /entries?path=` | `{path, entries: Entry[]}` |
| `GET/HEAD /content?path=&inline=1` | Attachment by default; `inline=1` or `inline=true` selects an allow-listed preview type. GET supports one byte range |
| `PUT /content?path=` | Raw octet-stream; new file only; 201 `{entry}` |
| `POST /directories` | JSON `{path}`; 201 `{entry}` |
| `POST /operations` | JSON `{action: "rename" | "move" | "copy", source, destination}`; 200 `{entry}` |
| `DELETE /entries?path=&recursive=false` | 204; root deletion forbidden; nonempty directories need explicit recursion |

Authentication may use `Authorization: Bearer <access-key>` or the issued session. Mutations check any supplied browser Origin, including public writes; session-authenticated mutations require the same-origin boundary. JSON session creation checks supplied Origin. All operations enforce server permissions and enabled modules. Explicit upload/general-management/rename may run without a key; published-entry deletion requires a configured key and authenticated admission. Empty configured keys reject startup. Missing, unauthorized or disabled capabilities do not become active because a client crafts a request.

Storage capabilities are separate from permissions. The filesystem provider supplies file and directory move/rename through exclusive native rename on Linux, Android and Apple-family targets; Windows reports both move capabilities as false. [Android foreground preview.2](../docs/distribution/android-preview.md) release-APK operations are verified on an API36 x86_64/4 KiB emulator, separately from physical arm64 acceptance. Directory copy is not yet implemented. Clients hide unsupported file/directory actions while keeping the operations supported by the actual provider available. Providers must still reject unsupported operations server-side.

Range behavior: full 200; satisfiable single ranges 206 with `Content-Range` and correct `Content-Length`; unsatisfiable ranges 416 with `bytes */size`; HEAD returns full metadata and zero body. Multiple ranges may be ignored in this first version. User files default to octet-stream attachments with `nosniff`.

`capabilities.inline_preview` is additive; clients receiving no flag must retain downloads without issuing preview requests. With `inline=1|true`, a server-side extension allow-list serves supported raster images, audio/video and text-like files using `Content-Disposition: inline`, a specific media type (text is always `text/plain; charset=utf-8`) and `Content-Security-Policy: sandbox; default-src 'none'`. HTML/HTM/XHTML, SVG/SVGZ, PDF, extensionless and unknown files remain octet-stream attachments. The option preserves authentication, download permission, enabled modules, HEAD/range handling and transfer accounting. The browser bounds text reads to 256 KiB and requires explicit loading for images over 32 MiB; those UI limits do not alter the download API. Its optional `rev` query parameter only distinguishes refreshed content URLs and is not an ETag or a server consistency guarantee.

The filesystem provider positions a range on the original opened handle; stream-only providers use a bounded forward-read fallback. Download buffers default to 128 KiB and can be tuned by a native host for subsequent requests. There is no HTTP tuning endpoint. Concurrent single-range requests are supported, but user-file ETag/If-Range validation, multi-range responses and durable transfer resume are not promised.

Uploads reject collisions, publish only after successful completion, enforce the streamed byte limit and clean unfinished staging files. Within one FsStore, active uploads reserve their root-to-parent directory identities through publication/receipt metadata and owned cancellation cleanup. Rename/move/removal of a reserved user directory returns the existing HTTP 400 error with code `conflict`; reads and unrelated sibling moves remain available, and the directory can be mutated after reservations release. This guarantee does not coordinate separate FsStore instances, processes or external host filesystem changes. The protocol does not claim resumability.

The filesystem provider offloads listings and upload setup, writes and durability preparation to operation-owned jobs. Dropping a pending operation joins its actual disk work and cleans its unpublished stage before drop ends; the owning upload future alone performs exclusive publication. Explicit service Stop cancels/drains request futures. Kernel calls cannot be interrupted, current-thread drop can wait synchronously, and a missed drain deadline reports a shutdown error rather than proof of completed cleanup. Dropping an unread HTTP body can close the transport or return a protocol/error response; Stop does not promise one upload error status. These implementation changes add no HTTP endpoint or resumability guarantee.

## Public resource delivery

Public pages and scripts outside `/api/v1` use an immutable, validated `WebBundle`. GET and HEAD resolve existing page aliases to the same resource. Other methods return 405 with `Allow: GET, HEAD`; a missing resource returns 404. The file-content Range contract above applies to user files; public resources deliver the complete selected representation.

Original and optional gzip representations have separate strong ETags, each a quoted SHA-256 digest of the encoded bytes. Accept-Encoding selects only stored representations using integer quality weights. Explicit coding preferences override wildcards; identity is accepted by default unless explicitly excluded or excluded by `*;q=0`. Conflicting repeated preferences use the lower weight. Missing/empty encoding fields select identity, and gzip wins an equal positive preference when a beneficial stored variant exists. No acceptable stored representation yields 406 with `Vary: Accept-Encoding` and `Cache-Control: no-store`.

Successful 200/HEAD/304 responses carry the selected ETag, MIME, `Vary: Accept-Encoding`, `X-Content-Type-Options: nosniff` and `Cache-Control: public, max-age=0, must-revalidate`. Gzip also carries `Content-Encoding: gzip`. Content-Length on 200/HEAD is the encoded GET body length; HEAD has no body. If-None-Match uses weak comparison for GET/HEAD, supports quoted lists and repeated fields, and accepts `*` as the sole value. Malformed validators do not suppress a required body. A match returns an empty 304; Content-Length may be omitted, and any present value equals the complete selected GET length.

Original plus retained gzip payloads share the 128 MiB resource budget. Small, incompressible or budget-excluded resources remain available as identity. Their content and validators stay fixed for the bundle lifetime; a rebuilt snapshot with different bytes gets new validators. These public validators do not authorize file APIs or provide user-file consistency/resume guarantees.

## Rust application controls

These are in-process Rust interfaces, not HTTP configuration/history endpoints or new Tauri IPC commands. `RunningServer::policy_control()` returns a `PolicyControl`; `router_with_store_and_policy` provides the same authority for an injected-provider router. Status returns `{revision, permissions, auth_required}`. `PolicyUpdate` contains `expected_revision`, complete permissions and `KeyUpdate::{Keep,Replace(String),Remove}`. Validation rejects stale revisions, blank keys, unkeyed deletion and enabling absent modules before atomically replacing the entire snapshot.

Permission-only updates retain existing sessions. Key replacement rejects old credentials for subsequent admissions. Already-admitted handlers and GET bodies retain their original immutable policy/auth snapshot and streamed work. Permission changes do not rebind a listener or stop requests; explicit service Stop still cancels/drains owned work. Slint implements in-process permission Apply while keeping the configured key; live key controls, Tauri live settings and uninterrupted browser upload ownership across authentication screens remain pending.

`SharingPermissions` contains independent `{upload, manage, rename, delete}` flags, mapped to the complete policy with list/download enabled. `HostController::with_live_permissions` opts into fixed `files`/`uploads`/`manage` availability at listener start. `start_with_permissions_checked` accepts these explicit flags, `policy_status` returns actual policy and `update_permissions(expected_revision, permissions)` uses `KeyUpdate::Keep`, preserving credentials, listener, root, port, endpoints, diagnostics and transfer observations. Stale revisions, unkeyed deletion and absent-module expansion leave the current policy intact. `HostSession` adds `StartWithPermissions`, `UpdatePermissions`, optional actual `SessionSnapshot.policy` and typed permission/policy problems; interruption confirmation blocks updates. Legacy `StartOptions`, `ActiveSettings`, `HostStatus` and Tauri commands remain unchanged.

The receiving browser obtains permission context initially. Native Apply changes server checks for subsequent admissions immediately; reload the receiving page to update its visible permission actions. No permission broadcast, automatic context refresh or browser live settings endpoint is added.

`RunningServer::transfer_control()` returns process-local `TransferControl` observations: `{active, records}`. Each record contains `{id, kind, path, policy_revision, total, bytes, state, started_ms, finished_ms}`; kind is upload/download/copy and state is active/published/served/interrupted/failed. Paths remain relative. Leases begin before pending provider work and span GET response-body lifetime; HEAD creates no transfer. At most 1,024 active and 200 terminal records are retained; capacity rejection never evicts active work. There is no background sampler.

Upload/download byte counts observe stream bodies, not network packet accounting. Published records follow successful storage publication; Served means body bytes passed downstream, not recipient saving or durable storage. Native presentation labels those states Saved and Sent without renaming the protocol states. Opaque copy receipts supply a known published size when available; otherwise `total=null` and `bytes=0` mean unmeasured accounting. History is not persisted and cannot supply durable resume/crash recovery. Durable native history/safe-open, live key controls and Tauri live-setting integration remain pending.

`HostController::begin_diagnostic_test(path, connections)` returns an opaque `DiagnosticTask`, whose consuming async `run()` uses the existing real client. `run_diagnostic_test` remains the compatible legacy wrapper. `HostSession` adds short `SetDiagnosticMode(bool)`, `SetDownloadBuffer(usize)`, `ResetDiagnosticSettings`, `RunDiagnosticTest {path, connections}` and `CancelDiagnosticTest` commands. `SessionSnapshot.diagnostics` contains `SessionDiagnostics {status: DiagnosticStatus, problem: Option<String>}`; diagnostic failures do not replace sharing/permission problems. Launch acknowledgement precedes sample completion. The session owns one concurrent task, consumes its outcome and joins it after a completion notification; a long sample never occupies the FIFO command path.

Cancel joins the owned probe; disable/confirmed Stop/Close/shutdown cancel and join, clear results and reset settings. Pending interruption denies enable/tuning/Run while permitting cancel/disable; canceled interruption preserves current work. Later sessions cannot receive old outcomes. These are in-process controls, with unchanged DiagnosticStatus/Report and Tauri serialization, no new Tauri command and no HTTP tuning endpoint.

## Native host command boundary

CLI/native setup defaults to port 5050. Native Start retries only a real
address-in-use bind failure, advancing by one across at most 20 consecutive
ports without wrapping beyond 65535. Port zero requests one OS-assigned port.
Status and addresses always use the actual successful port. The current native
setup page retains that value for the next start, including recovery from an
active-status reload; a fresh stopped app session defaults to 5050. Strict
Rust start/start_with_store preserve exact-address binding.

iOS uses the same local-main-window command boundary as the Android private
foreground host: no folder replacement or local manager, suspension closes
sharing, resume only restores eligibility, and saved files outlive a service
session. Its packaged resources are independent of its private shared root.
This simulator-tested contract does not establish scoped documents, indefinite
background service, signing or physical-device operation.

This is a Tauri IPC contract for the local desktop/Android `main` window, separate from HTTP API v1. The external file-manager webview/browser receives no native command capability.

`HostStatus`: `{root: string | null, running: boolean, managerUrl: string | null, addresses: string[], activeSettings: ActiveSettings | null, capabilities: HostCapabilities}`. Native controls can access the locally selected absolute root; HTTP responses still do not expose it. The Android UI presents app-storage copy instead of that private path.

`addresses` retains its existing string-array shape and now follows deterministic endpoint order: Wi-Fi, wired, unknown, down links, virtual, with loopback handled last in the Slint session. Duplicate addresses retain their best available link classification. Linux/Android labels use platform facts; Windows/macOS may remain unknown. Slint's `SessionSnapshot.endpoints` includes interface/link labels in process; it adds no Tauri IPC command or HTTP model. Ordering is a presentation recommendation, not proof that another device can reach an address.

`HostCapabilities`: `{storageKind: "folder" | "app-private", chooseFolder: boolean, openManager: boolean, foregroundOnly: boolean}`. Desktop values are `folder/true/true/false`; the Android foreground preview uses `app-private/false/false/true`. The field is additive; clients receiving older status without it use desktop defaults. These local host capabilities are distinct from `/context` storage capabilities.

`ActiveSettings`: `{network: boolean, port: number, uploads: boolean, manage: boolean, authRequired: boolean}`. These are sanitized effective settings. The port is the actual listener port, including an automatically assigned port. Settings exist only while running and are cleared before stopping. Status never returns a key. The transitional host coalesces timer/focus `host_status` refreshes while one passive request is pending; explicit Start/Stop use separate action ownership and invalidate older replies, preserving their resulting state.

| Command | Arguments / result |
| --- | --- |
| `host_status` | No arguments; `HostStatus` |
| `choose_folder` | No JavaScript path argument; real native picker then `HostStatus` |
| `start_service` | `{options: {network, port, uploads, manage, key: string | null}}`; `HostStatus` |
| `stop_service` | No arguments; `HostStatus` after controlled shutdown |
| `open_manager` | No arguments; open/reuse the exact loopback-origin manager |
| `create_access_key` | No arguments; fresh OS-random key, never added to status |
| `open_address` | `{address: string}`; open a current session address in the system browser |
| `copy_address` | `{address: string}`; copy a current session address through Android's clipboard |

Android `choose_folder` and `open_manager` reject unsupported actions in native code. The private root is preselected and immutable to the UI. Start is rejected while suspended, during a pending background drain or after final shutdown begins; a suspension racing an awaited start stops that new listener. Home/root Back stops sharing, resume never starts it automatically, and saved files survive Activity recreation or a fresh process. The older foreground preview has no native foreground Service, SAF grant or local manager Activity.

That suspension policy describes the published older preview. Published Android preview.4
background source advertises additive `backgroundSharing: true`, establishes
its foreground service before binding and retains the listener on Home while
ownership is active. Notification/explicit Stop, task removal or service timeout
drains the listener. Resume does not restart a stopped session. Opening/copying
requires the main window and exact membership in current public addresses;
arbitrary URLs, added credentials and stale session addresses are rejected.
These commands are not HTTP routes or manager-window capabilities.

The main native window also exposes temporary diagnostics. Five app-name activations within five seconds reveal its UI; the gesture does not authorize any command. Every command retains the main-window and active-application checks. No HTTP route or external manager capability grants these controls.

`DiagnosticReport`: `{bytes: number, durationMs: number, mibPerSecond: number, bufferKib: number, connections: number}`.

`DiagnosticStatus`: `{enabled: boolean, running: boolean, bufferKib: number, defaultBufferKib: number, probeState: "idle" | "running", result: DiagnosticReport | null}`. `running` and `probeState` describe the owned test; service state remains in `HostStatus`. These records contain no access key or absolute path.

| Diagnostic command | Arguments / result |
| --- | --- |
| `diagnostic_status` | No arguments; `DiagnosticStatus` |
| `set_diagnostic_mode` | `{enabled: boolean}`; `DiagnosticStatus` |
| `set_download_buffer` | `{kib: number}`; `DiagnosticStatus`, accepting 16–128 in steps of 16 |
| `reset_diagnostic_settings` | No arguments; `DiagnosticStatus`, restoring the default 128 KiB |
| `run_diagnostic_test` | `{path: string, connections: 1 | 2 | 4 | 8}`; `DiagnosticReport` |
| `cancel_diagnostic_test` | No arguments; `DiagnosticStatus` |

Settings require enabled diagnostics and a running service; invalid values preserve the current buffer. Changing settings during a test is rejected. Each download retains its buffer at request entry. Mode disable and service Stop cancel the probe, clear its result and restore defaults.

The native UI owns replies by service session/action. Stop/restart releases the old controls and invalidates pending initialization, settings/test replies, notices, errors and finalizers. An obsolete completion cannot restore an old result or unlock a newer action; Cancel/Close retain the current action's cancellation and focus ownership.

The test requests a nonempty root-relative file from the active service's IPv4 loopback endpoint using normal authentication and protected-file checks. The path is bounded to 4,096 UTF-8 bytes. It sends HEAD followed by single-range GETs, partitioning at most the first 64 MiB among the selected number of nonempty ranges; files shorter than the chosen connection count are rejected. Responses must match the expected status, range and length. Content is drained without saving it, one application-wide test permit prevents overlap across service restarts, and the whole operation is bounded to 30 seconds. Cancellation and caller drop release owned network work. The report is a local timing sample rather than a checksum, version-consistency guarantee or external network measurement.

The UI keeps stopped setup drafts separate from running settings. After a reload it displays the effective status and whether a key is configured; it does not recover or persist the key through browser storage. A pending folder dialog must not block application shutdown or apply a late root selection after exit begins.
