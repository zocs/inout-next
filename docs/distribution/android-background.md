# Android sharing lifecycle

## Ownership

The Tauri Android preview uses an owned foreground service for active sharing. Activity recreation or Home does not automatically stop that service. Notification Open/Stop reflects the running listener. Task removal, process death, explicit Stop or platform timeout can end sharing.

## Starting and stopping

Start follows explicit directory selection and a fresh storage-grant check. The notification address is published after listener startup. Stop cancels service-owned work and clears optional session text. Access keys are not persisted.

The Quick Settings tile can stop an active listener or restart retained confirmed in-process setup after grant checks. A cold process opens setup rather than silently starting with incomplete configuration.

## Platform limits

Foreground-service declarations do not guarantee battery-policy or manufacturer behavior. Physical-device notification permission, revoked grants, background transitions, timeouts, power and tile interactions require validation. Do not describe a desktop native renderer as supplying Android lifecycle adapters.

See [Android usage](android-preview.md), [platforms](../platforms.md) and [store requirements](store-readiness.md).
