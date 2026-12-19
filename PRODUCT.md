# inout product context

inout lets one device share a chosen desktop directory or the mobile previews' app-private storage and lets other devices manage files through a browser. Transfers stay on the selected host/network. The project serves offline LANs, personal devices and industrial environments where installing a client on every receiving device is impractical. The repository and distribution slug remain `inout-next`; display branding is independently configurable.

The product is an independent HTTP file service with a modern web interface. The common runtime is Rust; Next.js builds static UI assets. Tauri adds transitional desktop and mobile hosts. Android preview.4 shares app-private storage through a native dataSync foreground Service; an owned session survives Home and Activity recreation. Stop, task removal, process death, timeout or battery policy can end it. iOS remains foreground-only; SAF storage adapters remain pending.

Primary tasks are browsing, uploading, downloading, creating folders, renaming, moving, copying files and deleting. Show actual permissions, retain useful error state, and distinguish sent upload bytes from confirmed publication. Names and module availability come from configuration/server manifests.

Windows, Linux, macOS and Android are product targets, with an unreleased iOS private-storage foreground composition verified on a simulator. [Preview.4](docs/distribution/preview-0.1.1-4.md) supplies a signed Android ARM64 direct APK and Intel/Apple Silicon macOS DMGs. Intel launch/quit and iOS simulator native tests pass; ARM Mac has compilation/package checks only. Platform readiness is recorded per artifact and test rather than inferred from framework support. See the [platform matrix](docs/platforms.md).
