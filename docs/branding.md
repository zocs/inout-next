# Branding and native identity

macOS egui trial bundles preserve Inout Next.app and io.github.zocs.inoutnext from config/native-identity.json, while displaying the product name from product.json. Keep the unsigned trial separate from installed Tauri editions sharing this identity. No new signing key or installation identity is introduced.

egui trial ZIPs use the explicit native-egui-trial suffix and internal share-native-egui executable. Display metadata remains in product.json. These unsigned comparison archives do not change stable native IDs, upgrade identity or signing keys.

Native trial archives use the product slug/version and the explicit native-slint-trial suffix; the legacy AppImage also includes ubuntu18. The internal executable remains share-native-slint. This distribution change creates no new native application ID, signing key or Tauri installation identity. Trial suffixes identify evaluation scope, not a new product brand.

## 0.1.2 native presentation

Home, Settings, About, tools and tray labels use product/i18n data. The About sentence is “也许是更友好的可控文件传输工具” in Simplified Chinese. This update changes neither native application IDs nor resource/install/upgrade/signing identities. Portable ZIP names use the product slug/version; the internal executable remains share-desktop.exe. Android notification/tile names use the existing generated product string.

The [0.1.1 release](distribution/0.1.1.md) displays **inout** while the repository/distribution slug remains inout-next. Brand values come from product.json; internal package/module names remain independent.

## Stable installation values

config/native-identity.json retains application ID io.github.zocs.inoutnext, native package/resource name Inout Next and WiX upgrade code ccf507b8-b478-5af7-855b-a5e8fb9bc2d1. Android previews use the explicitly configured preview suffix and retain their channel certificate. Slint packaging is an independent optional trial.

Display-name changes regenerate labels, wordmark, metadata and package display text, while preserving IDs, resource/install/upgrade values and signing identity. A migration of installation identity is separate work requiring explicit channel and installed-upgrade verification. Changing a display name must not silently create a new application or signing channel.

## Presentation

The reusable dot-matrix wordmark preserves accessible text and a no-script startup fallback. Startup releases ready controls immediately, respects reduced motion and uses no downloaded branding font or per-dot timer loop. Long/custom names must fit browser/native layouts.

Frosted browser/Tauri surfaces follow the design system with opaque contrast/transparency fallbacks. Primary address/QR precede secondary actions, and help is disclosed when requested. Slint's localized native themes and authored controls remain under renderer evaluation; compilation does not prove target-device typography, accessibility or frame timing.

Verify generated metadata, emitted resource/install identities, package contents and channel signatures independently. See [design](../DESIGN.md), [signing](distribution/signing.md), [native evaluation](native-gui.md) and [platforms](platforms.md).

The0.1.2 icon follows FileInfra's light paper outline/two arrows, with precise
geometry and an indigo inbound arrow. Generated SVG/PNG/ICO/ICNS and Android
adaptive/monochrome resources share the same mark; small desktop sizes use
optical stroke adjustment. No installation/signing identifier changes occur.
