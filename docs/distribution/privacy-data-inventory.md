# Privacy data inventory

Current scope includes [0.1.2-alpha.1](0.1.2-alpha.1.md) and the retained [0.1.1](0.1.1.md) channel. This is an implementation inventory for product/distribution disclosures; channel policies and store forms require their own review. No application telemetry or relay is introduced by the current service.

| Data | Use | Lifetime and boundary |
| --- | --- | --- |
| Shared names/metadata/files | Authorized browsing and transfer between receiving browser and sharing device | Selected provider root; saved files persist until user removal; host absolute root is not exposed by file API |
| Access key | File/API authentication and authenticated local diagnostics | Runtime/private CLI key file; no native preference or browser-storage recovery; status returns only configured state |
| Folder selection | Native picker and startup | Validated native last-folder preference; never auto-starts or exposes preferences as shared files |
| Language/theme/sharing drafts | Local presentation/setup | Validated browser localStorage or native preferences, including egui tools/reduced-motion/closing choices; key and live policy revision excluded |
| Transfers/diagnostics | Progress, current-run receipts and owned loopback tests | Bounded process-local observations; no durable public history or telemetry; explicit Stop/close cleans diagnostic ownership |
| Public-resource variants | Static UI delivery and validators | Bounded immutable startup snapshot/embedded data; not a user-file cache |
| Preview bytes | Bounded text/image/media preview | Authorized download API and browser memory; no additional persistent preview store |

Page switches retain unsent tools drafts and QR input while the authorized session is mounted; hidden tools pause polling. Leaving that session unmounts browser state, and Stop clears shared text. Android certificate migration requires backup before uninstalling the earlier Debug-signed app; uninstall removes app-private data. Application-signing keys are separate from shared files and diagnostics.

## Platform permissions and persistence

Android requests network/foreground-service/notification permissions, MANAGE_EXTERNAL_STORAGE on modern versions, and version-limited READ/WRITE_EXTERNAL_STORAGE. External access is requested after user folder selection and checked again on Start; Android10 retains its explicit legacy-storage manifest adaptation. App-private sharing does not require external grants. Foreground notification ownership supports continued sharing across Home and notification Stop. No camera/location/battery-exemption request is added. SAF/cloud-document grants remain future provider work.

iOS uses private shared storage, bundle resources and local-network purpose/limited local-network ATS declarations. It declares no unlimited background sharing. Foreground loss stops the listener; returning requires manual Start. Security-scoped document selection and signed device acceptance remain separate.

Android fixes a provider-validated private UI resource snapshot in memory before external folder selection; no user-file mount supplies public pages and no extra persistent preview cache is introduced. Desktop uses native directory selection and isolated loopback manager navigation. Slint preferences retain validated drafts without keys; masked/shown key clipboard exports are protected. Diagnostic results, paths and buffers are temporary. Provider cancellation retains underlying work until cleanup/publication is settled; crashes may leave staging because durable recovery is unfinished.

HTTP authentication does not encrypt credentials, relative metadata or transferred bytes. Files travel directly between the user's browser and sharing service. Users should use a trusted network and explicitly enable writable capabilities. Preview/download capability does not grant management permission. See [API](../../contracts/api-v1.md), [architecture](../architecture.md), [signing](signing.md) and [store gates](store-readiness.md).
