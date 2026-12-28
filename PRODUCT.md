# Product

inout lets one device share a folder with another device's browser. The [0.1.1 regular release](docs/distribution/0.1.1.md) combines the independent Rust service, static browser manager and transitional Tauri hosts. Slint remains an opt-in desktop trial.

The default experience shows readiness, Start/Stop and the primary connection address/QR. Secondary addresses and guidance fold. Native folder selection is remembered without automatically starting the service. Other devices browse/download; users explicitly enable upload or management, and deletion requires an access key.

English, Simplified Chinese, Traditional Chinese and four themes preserve ongoing tasks. Long folders support return-to-top; bounded text/image/media previews use authorized downloads. Errors and uncertain publication receipts expose clear recovery. HTTP access control does not encrypt credentials or transfers, so sharing belongs on a trusted network.

Desktop provides a selected root and isolated loopback manager. Android has private storage, user-initiated external authorization and owned foreground sharing with notification Stop. iOS private sharing ends on foreground loss. Platform, installed-upgrade, signing and device limits remain explicit in [platform readiness](docs/platforms.md).

The [technology direction](ROADMAP.md#technology-direction) keeps Rust storage/HTTP/host contracts and static Vite + React pages. Evaluate Slint first, egui as fallback, before replacing Tauri. Durable resume/crash recovery, additional providers/scoped documents, physical-device validation and stores remain roadmap work.
