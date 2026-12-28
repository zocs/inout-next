# Branding and native identity

The [0.1.1 release](distribution/0.1.1.md) displays **inout** while the repository/distribution slug remains inout-next. Brand values come from product.json; internal package/module names remain independent.

## Stable installation values

config/native-identity.json retains application ID io.github.zocs.inoutnext, native package/resource name Inout Next and WiX upgrade code ccf507b8-b478-5af7-855b-a5e8fb9bc2d1. Android previews use the explicitly configured preview suffix and retain their channel certificate. Slint packaging is an independent optional trial.

Display-name changes regenerate labels, wordmark, metadata and package display text, while preserving IDs, resource/install/upgrade values and signing identity. A migration of installation identity is separate work requiring explicit channel and installed-upgrade verification. Changing a display name must not silently create a new application or signing channel.

## Presentation

The reusable dot-matrix wordmark preserves accessible text and a no-script startup fallback. Startup releases ready controls immediately, respects reduced motion and uses no downloaded branding font or per-dot timer loop. Long/custom names must fit browser/native layouts.

Frosted browser/Tauri surfaces follow the design system with opaque contrast/transparency fallbacks. Primary address/QR precede secondary actions, and help is disclosed when requested. Slint's localized native themes and authored controls remain under renderer evaluation; compilation does not prove target-device typography, accessibility or frame timing.

Verify generated metadata, emitted resource/install identities, package contents and channel signatures independently. See [design](../DESIGN.md), [signing](distribution/signing.md), [native evaluation](native-gui.md) and [platforms](platforms.md).
