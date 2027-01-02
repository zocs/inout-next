# Android sharing lifecycle

## Ownership

The Tauri Android preview uses an owned foreground service for active sharing. Activity recreation or Home does not automatically stop that service. Notification Open/Stop reflects the running listener. Task removal, process death, explicit Stop or platform timeout can end sharing.

## Starting and stopping

Start follows explicit directory selection and a fresh storage-grant check. The notification address is published after listener startup. Stop cancels service-owned work and clears optional session text. Access keys are not persisted.

The Quick Settings tile can stop an active listener or restart retained confirmed in-process setup after grant checks. A cold process opens setup rather than silently starting with incomplete configuration.

## Native egui candidate

The [alpha.1 client](0.1.2-alpha.1.md) uses GameActivity with the same Rust host/storage contracts and no WebView. Home/background retains the in-process host. A foreground notification uses actual listener addresses and explicit Open/Stop actions, guarded by service generations. Task removal and platform timeout stop owned sharing; cold process restart does not silently restore a listener. Android native input dialogs edit the key and shared text because direct toolkit IME composition is not accepted.

The ARM64 candidate has been exercised on API36 with emulator ARM64 translation. Physical-device power policies, notification denial, older Android and service timeouts remain acceptance gates. The native tile stops active sharing; inactive/cold use opens setup.

Alpha.1’s Android APK uses FileInfra’s certificate. Earlier Debug-signed installations require backup/uninstall; package ID/version are unchanged. This signing check adds no new physical lifecycle evidence.

## Platform limits

Foreground-service declarations do not guarantee battery-policy or manufacturer behavior. Physical-device notification permission, revoked grants, background transitions, timeouts, power and tile interactions require validation. Do not describe a desktop native renderer as supplying Android lifecycle adapters.

See [Android usage](android-preview.md), [platforms](../platforms.md) and [store requirements](store-readiness.md).
