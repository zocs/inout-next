# Branding and native identity

## Sources of truth

Release titles begin with the version and a short edition/status. Future alpha/beta/rc labels describe maturity; they do not change product display names, native identity or historical tags.

| Value | Source |
| --- | --- |
| Display name, description, version and distribution slug | product.json |
| Application ID, native product/resource name and upgrade identity | config/native-identity.json |
| Internal crate/module/executable names | Source code; independent of display branding |

The product name is inout; distribution slug is inout-next. Stable native values include io.github.zocs.inoutnext, Inout Next and the existing WiX upgrade code. Display changes must not create a new install/signing channel.

## Packaging

Future releases must identify both Intel and Apple Silicon macOS coverage and the iOS ARM64 device distribution channel. Renderer or architecture expansion preserves config/native-identity.json and established signing identities; do not create a new application ID or signing key to satisfy a package gate.

Tauri uses its stable installation identity. Slint and egui use explicit native-slint-trial/native-egui-trial suffixes and internal executables. macOS native packages wrap their renderer executable in Inout Next.app with the stable identifier. Keep unsigned trials separate from installed Tauri editions.

Android native comparisons retain the existing preview application ID. Alpha.1 explicitly changes its signer from Android Debug to FileInfra’s verified certificate while retaining version name0.1.2 and version code100011. Earlier Debug-signed installations cannot update directly; backup and uninstall are required. Historical releases retain their original certificates. Future preview updates preserve the new certificate and advance the version code. Framework/icon changes must not silently alter IDs or keys. See [signing](distribution/signing.md).

## Visual assets

Settings About displays © 2027 Zachary Jiang first, followed by a localized one-sentence introduction, the @zocs GitHub profile link and the application name/version. Keep this attribution separate from native installation and signing identities.

The dot-matrix wordmark retains accessible text/no-script fallback. Names may vary; long/custom names must fit layouts. The0.1.2 icon uses a paper/two-arrow mark inspired by FileInfra, with shared SVG/PNG/ICO/ICNS and Android adaptive/monochrome geometry. Both native previews retain these resources and notification/tile identity.

Current egui uses Apple-oriented desktop/mobile hierarchy; Slint preview.4 retains its prior Fluent/Cupertino evaluation. Use restrained materials with opaque contrast/transparency fallbacks. Verify small icons, typography and accessibility on target devices. See [design](../DESIGN.md) and [signing](distribution/signing.md).

Native Windows executable resources embed the shared icon, displayed name and stable product/resource identity. Android notifications and Quick Settings use the shared monochrome sharing mark.

The native Windows Common Controls v6 activation manifest is independent of display branding and signing identity. Adding it preserves existing application/package/resource names.

The egui window uses the product name without a framework suffix. Distribution filenames still distinguish the renderer. Browser, clipboard and QR icons are custom vector geometry with semantic names; no SF Symbols font or Apple asset is redistributed.

The alpha.1 egui window loads the shared rounded desktop PNG as its runtime icon. Windows resources, macOS bundles and Android launcher resources retain the established ICO/ICNS/adaptive assets and installation identities.

Egui uses the rounded, transparent desktop PNG generated from the same document/arrow geometry as ICO/ICNS. Mobile uses its separate opaque icon. Icon changes preserve native identity and do not control signing; the Android certificate migration is documented separately.
