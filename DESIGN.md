# Design guidance

[0.1.1](docs/distribution/0.1.1.md) keeps the browser/Tauri presentation concise and accessible. Slint remains an independent optional trial; device typography, input and energy validation are separate.

## Hierarchy and materials

State and Start/Stop come before settings. Primary address and QR precede secondary actions; alternate addresses fold and explicitly switch the displayed primary. QR enlargement restores focus when closed. Storage/port/lifecycle details are disclosed on request. The browser side rail folds its three explanatory paragraphs rather than showing repeated advice by default.

Use restrained frosted header/dialog surfaces with opaque working panels. QR and file rows stay sharp. Unsupported blur, increased contrast and reduced transparency use solid materials. Keep errors, foreground restrictions and the key requirement for deletion visible. Use labelled controls and words alongside status icons; do not encode permissions only in color.

## Responsive and accessible behavior

Keep 320/390px mobile and wide desktop layouts within the viewport. Start/Stop remains in normal flow and never covers settings. Mobile native hosts use compact preferences. Directory names and URLs retain full accessible labels and actual destination values even when visual labels are compact.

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
