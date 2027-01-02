# Design guidance

## Platform direction

Current egui work follows [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/layout) for hierarchy and restrained motion, with [Fluent2](https://fluent2.microsoft.design/layout) switch styling. Desktop uses a responsive sidebar and toolbar; mobile uses bottom navigation. Slint’s earlier Fluent/Cupertino interface remains a historical comparison.

The minimum release platforms are Android, Windows, Linux, macOS Intel, macOS Apple Silicon and iOS. A toolkit theme alone does not provide mature application behavior or accessibility.

## Information hierarchy

Repository documentation opens with purpose, stable downloads and quick start. Release notes put changes and app downloads before developer artifacts, then installation, verification/limits and CI note. Retained previews have explicit status and platform scope.

Home contains selection, access settings, Start/Stop and connection. Settings contains language, appearance, supported background behavior and a brief About sentence. Do not show marketing introductions, redundant storage explanations or an App storage block on Home.

Idle sharing shows directory/files and detected shortcuts. Active sharing emphasizes the actual address/QR and Stop; secondary addresses fold. Each address can open its own QR without changing the preferred address. Optional tools appear only when enabled.

Use a4px spacing ramp, left-aligned labels, restrained surfaces and one primary action. Touch controls target48px. Materials need opaque contrast/transparency fallbacks; QR and file content remain sharp.

## Interaction and accessibility

Native Windows dialogs require Common Controls v6 activation in the executable manifest. Keep loader acceptance distinct from graphics readiness; egui's Glow interface requires working OpenGL 2.0+.

- Keep keyboard focus visible; controls have complete labels and state words.
- Dialogs block background interaction and return focus to their trigger.
- Long names/URLs remain accessible and fit narrow/wide viewports.
- Honor reduced motion; readiness never waits for decorative animation.
- Preserve drafts/selection/intentional outside focus across updates.
- Errors identify a failed action and recovery without reporting uncertain success.

Test actual interaction/accessibility and browser DOM/layout as well as screenshots. Native target-device input/fonts/screen readers are separate from browser tests.

## Permissions and records

Permissions use independent labelled states, not color alone. Deletion-key requirements stay visible. Published/Saved means server-side publication; Served/Sent does not prove recipient saving. Device sightings are observations, not active sockets.

Bounded previews use download authorization and retain download recovery. Diagnostics remain local and explicit.

## Branding and framework evaluation

Use the local dot-matrix wordmark and shared icon geometry with accessible text. Display branding comes from product.json; installation identity remains stable.

Compare Slint/egui under the same service contracts, workflow and device conditions. Current trial layouts have explicit feature gaps. Record packages, input, rendering, resources and performance separately. See [branding](docs/branding.md) and [native evaluation](docs/native-gui.md).

## Prior native comparison layout

Slint preview.4 and egui preview.5 share the prior Home/Settings task structure. Desktop uses compact upper navigation; Android uses bottom navigation and touch-sized controls. Selection precedes access flags and the single primary Start/Stop action; running state adds the preferred QR, folded alternatives, tools and bounded records. Keep technical evaluation copy in documentation, not About. egui Android uses native dialogs for input and a paged folder/file picker; every listed path is checked again at host admission.

Desktop background controls appear only after native status creation succeeds. Open restores the window; Stop reveals the shared interruption confirmation. Android uses bottom navigation and native input dialogs, with Slint Cupertino widgets and shared Apple-oriented semantic colors. Avoid stretching touch controls to fill empty pages.

Native comparison controls use system UI typography, legible selected-navigation contrast and separate error colors for light/dark surfaces. Mobile controls follow the system bars and use44px targets; Slint standard mobile widgets use Cupertino styling. Long desktop branding wraps navigation and truncates visible text while retaining the full accessible name.

Mobile Home/Settings use centered icon tabs with a56px navigation area and explicit light/dark contrast. The sharing and settings pages keep their own scroll area above the navigation and system gesture region.

Mobile scroll regions fill the space between the fixed header and bottom navigation. Verify actual navigation/action geometry at short and tall phone sizes; content-sized root layouts must not collapse the viewport or move navigation above the task.

## Current egui direction

Use Apple HIG for [layout](https://developer.apple.com/design/human-interface-guidelines/layout), [sidebars](https://developer.apple.com/design/human-interface-guidelines/sidebars) and [tab bars](https://developer.apple.com/design/human-interface-guidelines/tab-bars). Desktop uses a compact sidebar and toolbar, collapses navigation for narrow windows and bounds readable content width. Mobile keeps three stable labelled tabs. Share actions stay above navigation while content scrolls; Activity and Settings retain distinct tasks.

Grouped surfaces encode related selection/access/settings rows, with system UI fonts and separators. The connection QR is the active share’s focal point. Browser/clipboard/QR actions use custom scalable glyphs, hover help and accessibility names. Dialogs dim and block the base view. Closing offers background or stop-and-quit and may remember the choice; there is no standalone background button. White primary text uses a system-blue variant with at least4.5:1 contrast. Tests inspect real drawing geometry and input events across phone/small/large desktop sizes.

Slint preview.4 remains available for comparison; interface iteration currently prioritizes egui. This is an egui-rendered interface, not native SwiftUI/AppKit controls or a claim of full Apple platform acceptance.

Alpha.1 address rows reserve space for three trailing Copy/Open in browser/QR controls with 6px spacing. Truncate long visible addresses while retaining the full value in hover help and action payloads. The tools-page switch defaults on and remembers user disablement. Browser Shared folder and Tools remain in one rail on both pages, with current-page semantics and browser history; narrow screens place the available entries above the page. The egui runtime window uses the shared Tauri application icon.

Desktop Share uses two columns when width permits: selection/permissions occupy roughly two thirds, with a minimum300px connection/action column. Successful Start expands the QR from80px to at most214px over280ms, moving Stop below it. Compact desktop stacks actions near selection; mobile retains pinned actions. Quick folders use labels, outlined icon controls, selected states and path hover help. Page changes fade briefly (180ms); Fluent-style switches use20px outlined tracks,12px thumbs and theme-blue on state, easing out over160ms. Reduce motion disables transitions and initializes from macOS system preference. Motion never delays host commands.
