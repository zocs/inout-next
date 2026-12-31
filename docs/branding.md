# Branding and native identity

## Sources of truth

| Value | Source |
| --- | --- |
| Display name, description, version and distribution slug | product.json |
| Application ID, native product/resource name and upgrade identity | config/native-identity.json |
| Internal crate/module/executable names | Source code; independent of display branding |

The product name is inout; distribution slug is inout-next. Stable native values include io.github.zocs.inoutnext, Inout Next and the existing WiX upgrade code. Display changes must not create a new install/signing channel.

## Packaging

Tauri uses its stable installation identity. Slint and egui use explicit native-slint-trial/native-egui-trial suffixes and internal executables. macOS native packages wrap their renderer executable in Inout Next.app with the stable identifier. Keep unsigned trials separate from installed Tauri editions.

Both native Android candidates retain the established preview application ID/certificate; changing renderers replaces that preview. Preserve Android preview suffix/certificate continuity. No framework or icon change silently alters application IDs, upgrade values or signing keys.

## Visual assets

The development clients use the existing Tauri layout as their primary reference, retaining stable product/native identity. Arke is a GPUI application and only a visual reference; no AGPL source or artwork is imported.

The dot-matrix wordmark retains accessible text/no-script fallback. Names may vary; long/custom names must fit layouts. The0.1.2 icon uses a paper/two-arrow mark inspired by FileInfra, with shared SVG/PNG/ICO/ICNS and Android adaptive/monochrome geometry. Both native previews retain these resources and notification/tile identity.

Use restrained Fluent desktop and Apple mobile/web hierarchy, with opaque contrast/transparency fallbacks. Verify small icons, typography and accessibility on target devices. See [design](../DESIGN.md) and [signing](distribution/signing.md).

Native Windows executable resources embed the shared icon, displayed name and stable product/resource identity. Android notifications and Quick Settings use the shared monochrome sharing mark.
