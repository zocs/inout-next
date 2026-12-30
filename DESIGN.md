# Design guidance

The minimum platform scope includes Android, Windows, Linux and macOS. The egui macOS package retains the current desktop comparison layout; Apple-specific interaction, typography and mobile bottom navigation remain further evaluation work rather than automatic benefits of packaging.

The egui desktop trial implements compact top tabs, explicit directory/service hierarchy, quiet neutral surfaces, blue primary action and folded network alternatives. It follows Fluent2 layout/type guidance while preserving host confirmation/permissions. Actual interaction and contrast checks remain necessary; neither toolkit defaults nor visual similarity establish platform accessibility.

## Framework comparison

Evaluate Fluent desktop hierarchy, typography, compact navigation, focus and pointer targets in both Slint and egui/eframe. A framework’s default theme does not determine the finished application’s style. Keep Apple-oriented mobile/web guidance and shared service behavior; compare actual interaction and accessibility rather than screenshots alone. The current native compatibility packages retain the existing Slint trial layout and do not claim the Tauri redesign’s feature parity.

## 0.1.2 app workflow

Follow [Fluent 2 layout](https://fluent2.microsoft.design/layout), [Apple HIG layout](https://developer.apple.com/design/human-interface-guidelines/layout) and the [official Fluent UI repository](https://github.com/microsoft/fluentui). Use a 4 px spacing ramp, proximity for grouping, left-aligned labels and predictable Home/Settings navigation: compact top tabs on desktop and bottom navigation on mobile, with an optional Tools destination only while its service module is enabled. Use 48 px targets for native touch actions. Reserve primary emphasis for starting a prepared share and scanning its address; quiet controls expose alternatives.

Home has no marketing introduction or App storage block. Idle setup shows folder/files, system shortcuts, Start and access controls. Running setup hides disabled picker/shortcut actions, keeps Stop visible, folds access details and emphasizes QR/address. Each secondary address opens its own QR without changing the selected primary. QR dialog dismissal restores its own trigger focus. Settings holds language/theme, actual supported background behavior and one-line About; errors remain visible on the current page. Optional Tools is a workspace reached from the sharing connection, rather than a competing default home panel.

Host records label historical device sightings accurately; sent bytes do not imply receiver-side saving. Shared-text fields have stable accessible labels even with nonempty multiline content. QR styling keeps finder patterns square and uses UTF-8 byte encoding. Validate phone/desktop sizing, Chinese labels, reduced motion/contrast, keyboard interaction and actual browser transfers; native/device checks stay separate from DOM and screenshots.

[0.1.1](docs/distribution/0.1.1.md) keeps the browser/Tauri presentation concise and accessible. Slint remains an independent optional trial; device typography, input and energy validation are separate.

## Hierarchy and materials

State and Start/Stop come before settings. Primary address and QR precede secondary actions; alternate addresses fold and explicitly switch the displayed primary. QR enlargement restores focus when closed. Storage/port/lifecycle details are disclosed on request. The browser side rail folds its three explanatory paragraphs rather than showing repeated advice by default.

Use restrained frosted header/dialog surfaces with opaque working panels. QR and file rows stay sharp. Unsupported blur, increased contrast and reduced transparency use solid materials. Keep errors, foreground restrictions and the key requirement for deletion visible. Use labelled controls and words alongside status icons; do not encode permissions only in color.

## Responsive and accessible behavior

Keep 320/390px mobile and wide desktop layouts within the viewport. Start/Stop remains in normal flow and never covers settings. Native language/theme preferences live on Settings; browser manager preferences retain their compact layout. Directory names and URLs retain full accessible labels and actual destination values even when visual labels are compact.

Dialogs, disclosure controls, presets and recovery actions support keyboard interaction. Return-to-top appears only on long pages, keeps transfer/selection/drafts intact and respects reduced motion. Task completion restores only owned focus, preserving deliberately selected outside focus. Modal dialogs retain focus and block background navigation.

## Startup and branding

Use the reusable dot-matrix wordmark with accessible text and no-script fallback. Ready authentication/setup or recoverable errors release controls immediately. Startup does not replay on navigation or Start/Stop, has bounded cleanup and respects initial/live reduced motion. Its finite pixel signal introduces no artificial delay, downloaded font or per-dot timer.

Product names can vary; long/custom names must fit. Display branding comes from product.json, with native installation/resource/upgrade identity kept separate. See [branding](docs/branding.md).

## Transfers, permissions and errors

Independent allowed/unavailable permissions use labelled summaries. Saved means an acknowledged publication receipt; queued or sent bytes alone do not establish success. Invalid paths/metadata keep recovery instead of showing successful file operations. Empty-folder guidance is concise and natural in each language. Native startup failures remain localized when the shared host returns known errors.

Bounded previews follow download authorization and use supported text/image/media formats; oversized or unsupported content offers download. Diagnostic activation stays local and explicit, with owned completion/close behavior and no remote browser action.

## Native evaluation

Slint uses authored native controls, independent live permissions and a bounded runtime bridge. Its geometry/input tests are distinct from physical font/rendering, assistive input and presented frames. Adoption requires platform, input/accessibility, licensing/distribution and measured performance gates. See [native evaluation](docs/native-gui.md).

Inspect actual interaction, accessibility and DOM/layout as well as local screenshots. Keep screenshots and full design/review/validation records in ignored paths. Public documents contain product behavior and concise measured facts.
