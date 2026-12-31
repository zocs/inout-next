# Design guidance

## Platform direction

Use the current Tauri preview as the primary layout and feature reference for both native branches. FileInfra defines the functional baseline: notification/tray status and controls, tools, defaults/shortcuts and records. Arke supplies optional desktop visual observations only; it uses GPUI, not egui.

Use [Fluent2](https://fluent2.microsoft.design/layout) for desktop hierarchy and [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/layout) for mobile/web interaction. Desktop uses compact top navigation; mobile uses bottom navigation. Borrow useful patterns without replacing platform conventions indiscriminately.

The minimum release platforms are Android, Windows, Linux and macOS. A toolkit theme alone does not provide mature application behavior or accessibility.

## Information hierarchy

Home contains selection, access settings, Start/Stop and connection. Settings contains language, appearance, supported background behavior and a brief About sentence. Do not show marketing introductions, redundant storage explanations or an App storage block on Home.

Idle sharing shows directory/files and detected shortcuts. Active sharing emphasizes the actual address/QR and Stop; secondary addresses fold. Each address can open its own QR without changing the preferred address. Optional tools appear only when enabled.

Use a4px spacing ramp, left-aligned labels, restrained surfaces and one primary action. Touch controls target48px. Materials need opaque contrast/transparency fallbacks; QR and file content remain sharp.

## Interaction and accessibility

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

## Native Android layout

The Slint Android adapter uses bottom Home/Settings navigation, 44px actions, system font and shared semantic surface/accent/contrast tokens. Folder/file setup, permissions and Start/Stop precede running connection QR, folded alternatives and bounded records. Settings contains language/theme/port and brief About with required Slint attribution. Native dialogs supply directory/file and text/key/port input. Desktop retains compact upper tabs.

Desktop background controls appear only after native status creation succeeds. Open restores the window; Stop reveals the shared interruption confirmation. Android uses bottom navigation and native input dialogs, with Slint Cupertino widgets and shared Apple-oriented semantic colors. Avoid stretching touch controls to fill empty pages.

Native comparison controls use system UI typography, legible selected-navigation contrast and separate error colors for light/dark surfaces. Mobile controls follow the system bars and use44px targets; Slint standard mobile widgets use Cupertino styling. Long desktop branding wraps navigation and truncates visible text while retaining the full accessible name.

Mobile Home/Settings use centered icon tabs with a56px navigation area and explicit light/dark contrast. The sharing and settings pages keep their own scroll area above the navigation and system gesture region.

Mobile scroll regions fill the space between the fixed header and bottom navigation. Verify actual navigation/action geometry at short and tall phone sizes; content-sized root layouts must not collapse the viewport or move navigation above the task.
