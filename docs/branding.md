# Branding and identity

Compact permission choices draw their complete focus border inside the row, using the existing accent and selected background. This correction preserves palettes, wordmark, display metadata and all native installation/signing identifiers.

Edit the display values in `product.json`, then run `python3 scripts/sync_product.py` and rebuild. The sync command owns generated web product metadata, Tauri configuration and distribution metadata. Stable Rust/JavaScript package names remain independent of the display name. The public Product contract keeps its existing six fields.

The generated Tauri resource map also retains the common `LICENSES/public-assets.md` notice beside the separate `web/` tree. Its source/destination paths remain stable across display renames, independently of package IDs, installer labels and signing configuration.

`name`, `slug` and `description` control browser/API text, native window titles and portable/archive distribution text. `application_id` remains explicit. Native installation values additionally come from `config/native-identity.json`:

| Field | Role |
| --- | --- |
| `application_id` | Associates the stable native configuration with the public product; synchronization rejects a mismatch before changing generated files |
| `product_name` | Stable Tauri `productName`, Debian package/resource name and NSIS product/install/registry identity |
| `wix_upgrade_code` | Explicit stable WiX upgrade UUID, preserving the original CLI-inspected default without recomputing it from mutable display text |

OS package/install labels and native bundle filenames keep the stable installation name during a display-only rename. Window titles and browser labels use the new display name; portable filenames use the new slug. Changing the native installation name, application ID or upgrade UUID is an explicit migration that needs target upgrade verification. Repository renaming and signing-key continuity are separate concerns.

The current display name is the single lowercase word **inout**. The repository and distribution slug remain `inout-next`; the stable desktop installation name is `Inout Next` and the production application ID is `io.github.zocs.inoutnext`. This is a new installation identity, independent from FileInfra's `cc.merr.fileinfra`. Desktop installer/package labels can therefore still show `Inout Next`; a display rename alone does not change them.

The [Slint-first native trial](native-gui.md) preserves these branding/installation boundaries, with egui retained as the fallback. It compiles Product's name/version/description into the window and native5×7 pixel wordmark, with ordinary-text fallback for unsupported/long names. Rebranding requires rebuilding; internal executable/crate names remain stable. Startup follows controller readiness with a160ms opacity exit and180ms removal, or immediate removal under `INOUT_NATIVE_REDUCE_MOTION=1`. Native presentation preferences and sharing drafts are saved per user with atomic replacement, excluding access keys. Native OS motion detection remains pending; actual presented-frame/target checks are separate. Existing SVG/CSS and Tauri package identity results retain their transitional-host scope. Product-independent browser preference keys and native signing identity must survive display renames.

Independent permission drafts use the same native preferences file and application identity, with older preset-default compatibility. The compact neutral header keeps the compiled wordmark inside one accessible name button; five activations open diagnostics without changing module or command authority. Live Apply retains the key, listener and transfer ownership. Diagnostic path/settings/results remain temporary, and neither credentials nor live revision is persisted. The neutral palette and four readable accents retain inout’s layout. Desktop control density and the setup action after input choices change no branding configuration, package/resource/install/upgrade or signing value. About shows product name/version/description, necessary framework/licence information and Close, without a development-status label. The single accepted-Start connection fade respects explicit reduced motion and retains separate readiness/focus ownership.

Windows can use software rendering when the preferred OpenGL renderer cannot initialize. Both paths retain the same compiled wordmark, catalogs and identity; the fallback adds no bitmap brand asset or service restart. Controller readiness and accessible input readback remain distinct from displayed animation and frame measurements.

The [Android foreground preview.2](distribution/android-preview.md) uses `io.github.zocs.inoutnext.preview` and explicit version code `100001`, separately configured in the Android overlay/scaffold. Its installed label is derived from Product's display name, **inout**. Rebuilding a display rename preserves the preview ID, version-code policy and retained preview certificate. The preview installs independently from FileInfra and the future production app; its private files are not automatically migrated between these identities.

The service reports its configured product in the API. The browser consumes that value after loading so a storage/host module does not bake in a brand. Generated metadata supplies the build-time page/window title and the separate stable native bundle identity. The Vite build renders the page title, description and initial product wordmark through React escaping, then hydrates the same initial tree. Static `out/` and `_next/` paths remain independent of display names and native installation values.

Listing and upload disk jobs belong to the shared storage operation, independently of branding or presentation state. Display/theme changes preserve admitted work; explicit confirmed Stop/close waits for owned cleanup or reports a shutdown failure. [Storage I/O](architecture.md) has local core/CLI verification with its own runtime scope, while the native wordmark and input checks keep their earlier executable provenance.

The app header, footer and startup presentation share a memoized product-aware dot-matrix SVG wordmark built from local 5×7 glyph geometry. ASCII uppercase/lowercase letters and digits use the matrix up to eight characters; unsupported or longer names use wrapped text. An accessible plain-name equivalent remains available. It needs no downloaded font, bitmap asset or per-dot animation. Branding is presentation; native diagnostic authority still comes from the command/window boundary.

Startup dismissal follows actual initial web/native readiness, including authentication, stopped/no-folder setup and recoverable connection errors. There is no artificial minimum loading interval or fake progress. Opacity/transform motion uses the shared CSS timing, currently 160 ms. Cleanup reads actual computed transition durations and delays, capped at one second; ready controls never depend on an animation-completion event. Initial or live reduced-motion preference ends cleanup immediately at readiness. Escape can dismiss the waiting presentation without stopping sharing; later navigation and Start/Stop do not replay it. Browser cases cover 40/160/360 ms timings, alternate wordmarks/text and responsive layouts; they do not establish native device frame times.

For example, changing the display brand to Harbor updates web/API/window text and produces `harbor-0.1.0-linux-x64-server.zip`, while native installation name remains Inout Next and application ID remains `io.github.zocs.inoutnext`. Generated-consumer checks and emitted Debian/NSIS identity comparisons verify that separation. Package/template checks are separate from installed upgrades, MSI and runtime rebranding; see [platforms](platforms.md).

After a native release build and web export, Linux can run the isolated Debian check:

```sh
python3 scripts/verify_native_identity.py \
  --binary target/release/share-desktop \
  --target x86_64-unknown-linux-gnu --bundle deb \
  --report .local/verification/native-identity-linux.json
```

Windows CI uses the corresponding `share-desktop.exe`/target and `--bundle nsis` to compare emitted installer templates. These fixtures repackage an existing executable and verify package/template identity, unchanged source/export, window-title configuration and explicit WiX UUID invariance. They do not compile a renamed native application, install an upgrade or verify an MSI installer.

`share-server`, `share-desktop` and `share-native-slint`, the `files`/`uploads`/`manage` module IDs and reserved staging namespace are stable implementation identifiers. They are not derived from displayed branding and do not need renaming to change the product. Runtime CLI branding can use `--product-file`; native metadata is rebuilt from Product. CI artifact labels and portable filenames consume the product slug. The trial ZIP uses the explicit `native-slint-trial` suffix to distinguish its composition, while the application still displays the single word **inout**.

The neutral transfer icon is generated by `scripts/create_icons.py`; [icon provenance](../apps/desktop/src-tauri/icons/README.md) documents its reproducible PNG/ICO/ICNS origin. Android direct previews use a retained private preview certificate; production/store signing remains an independent decision described in [signing guidance](distribution/signing.md).

## Store Identity and Signing Preparation

The [dated store research](distribution/store-readiness.md) proposes retaining `io.github.zocs.inoutnext` as the canonical mobile/store candidate; the existing desktop identifier does not prove store registration or namespace availability. Verify ownership/availability before first submission. Android application ID and Apple Bundle ID/Team relationships remain stable across display renames. App Store display names and listing text can change separately after an appropriate rebuild/listing update.

Android `versionCode` and Apple build numbers must be explicit, monotonic platform/distribution values, allowing more than one preview under the same display version and any intentional ABI/channel variants. Do not derive signing keys, store identities or build codes solely from the mutable slug. Preserve the six-field public Product contract.

A keystore alias selects the key entry inside a keystore; it does not set the application's name. Changing that alias cannot fix an incompatible signing certificate or rename an installed app. Keep aliases/key paths/passwords in explicit signing configuration and preserve signer fingerprints; no brand synchronization rewrites them. Play app-signing keys and upload keys have different roles. Apple signing/API keys and profiles are likewise independent of display branding and Git. [Signing and application identity](distribution/signing.md) explains reuse of FileInfra's certificate with different package IDs, signature-level trust and cross-channel updates.

F-Droid normally signs with its own key. Attempt reproducible upstream-signed APK verification early if same-ID cross-channel updates are intended, and evaluate a developer-held application signing key with a separate Play upload key before enrollment. If channels use different certificates, define identity/upgrade/data-migration consequences before first distribution; no automatic alias/product rename resolves that difference. The direct preview certificate does not establish production signing, store accounts, namespace ownership or registration.
