# Emulator UI performance checks

The named measurements below retain their original APK/build scope. They are not alpha.1 performance or physical-device acceptance. Use local checks first, inspect RAM/pressure and existing workloads before emulator use, and reserve bounded CI runs for unresolved target gaps.

The Android runtime workflow can compare two inspected direct APKs on the same
API36 x86_64 emulator. Set `verified_run` to the current completed build and
`performance_baseline_run` to a prior completed main build. Production source
and candidate hashes are checked before reuse; the baseline APK must match its
successful build/inspection report. No private signing key is needed.

The comparison installs clean APKs in baseline/current/current/baseline order.
`performance_only=true` skips the accepted functional suites.
`performance_display_comparison=true` holds the current APK fixed and compares
native/scaled/scaled/native display pixels, scaling density with size to keep
logical layout stable. Original display and animation settings are restored.
The probe records a bounded system-settling period before sampling.
Each trial measures three cold Activity launches, 24 theme changes, 12 seconds
of active-sharing idle time and 12 scroll gestures. Android animations use scale1
and the original settings are restored. Sharing must remain reachable.

Android `gfxinfo framestats` supplies rendered/janky-frame counters and sampled
frame durations. Reported p50/p95 durations use completed-minus-intended timestamps
from valid frames; the timestamp ring is finite. Zero idle frames is valid and
does not imply an invented FPS value. Main-process PSS and short `top` CPU samples
are separate from WebView renderer, system and host costs. Activity `TotalTime`
measures Android startup; accessibility-based readiness includes automation
overhead and must not be reported as pure application input latency.

Raw diagnostics and accessibility XML remain in ignored validation artifacts.
The public report records the environment, versions, sample counts and concise
measured results. Screenshots are not inspected. A successful probe means usable
performance evidence was collected, rather than automatic acceptance of every
frame rate. Repeat comparable workloads before attributing small differences to
an implementation change.

The first completed [same-emulator comparison](https://github.com/zocs/inout-next/actions/runs/50326608554)
uses current build100004 and prior build100003. Current theme-change p95 frame
duration is185.8–189.9ms; the later prior-version trial is204.4ms. Scroll p95
is230.5–257.3ms for current and248.1–253.4ms for prior. These software-rendered
results still contain substantial jank and do not establish a smoothness pass.
The first baseline trial has heavy system initialization load; later trials
are quieter, so apparent startup/memory gains must not be attributed solely to
the app change. Both versions render zero new frames during12-second sharing
idle samples; short main-process CPU samples report0%. Warm-trial main PSS is
about96–101MiB. A fixed-version pixel-count experiment further separates
virtual graphics costs from application work.

## Theme optimization

[Final build100006 comparison](https://github.com/zocs/inout-next/actions/runs/50355285103)
uses the same emulator and ABBA order against released build100004. Theme
changes apply before paint and temporarily suppress cross-palette button
interpolation. The original vector QR remains in the final implementation.

| Observation, two trials per APK | Prior100004 | Final100006 |
| --- | ---: | ---: |
| Frames for24 theme changes | 106–111 | 47–48 |
| Theme-change frame p95 | 220.1–220.9ms | 84.0–85.6ms |
| Scroll frame p95 | 154.2–240.1ms | 169.3–275.7ms |
| New frames during sharing idle | 0 | 0 |
| Idle main-process PSS | 94.9–95.4MiB | 95.0–95.1MiB |

The theme workload reduces p95 frame duration by about61% and renders roughly
55–58% fewer frames. Scroll has substantial variability and no demonstrated
gain; the software-rendered emulator still does not establish a60fps pass.
Separate desktop Chromium tracing observes140→96 paint events for24 theme
choices, with21.6→17.2ms aggregate paint CPU time. Those tracing figures are not
Android frame or input-latency measurements.

Both preview/direct APK functional suites pass alongside performance sampling,
including native address actions, background access, notification Stop, file
persistence and incomplete-upload cleanup.

## Fixed-APK pixel comparison

[Completed four-trial comparison](https://github.com/zocs/inout-next/actions/runs/50335810236)
holds build100004 fixed and scales density with pixels, preserving logical
layout. System settling and animation scale1 are recorded.

| Observation, two trials per setting | 1080×2400, density420 | 720×1600, density280 |
| --- | ---: | ---: |
| Theme-change frame p95 | 217.8–220.4ms | 139.5–183.0ms |
| Scroll frame p95 | 251.1–276.6ms | 175.4–183.1ms |
| New frames during sharing idle | 0 | 0 |
| Idle main-process PSS | 82.7–83.0MiB | 82.5–82.6MiB |

Pixel count materially affects this software-rendered pipeline. The comparison
does not establish a60fps pass, or eliminate application-side work. Display
settings are restored after the diagnostic experiment. Current implementation
work reduces cross-theme button interpolation and retains the memoized vector QR;
rebuilt APK comparison is tracked separately from this fixed-version experiment.

Emulators are useful for finding frame stalls, excessive rendering, memory
growth and slow interactions early. A smooth emulator workflow is a practical
development gate; physical-device GPU, WebView, thermal and power behavior remain
separate confirmation. Frame/CPU figures from a hosted software-rendered emulator
are not a direct prediction of a stronger device's exact numbers.
