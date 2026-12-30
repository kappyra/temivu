# Changelog

All notable changes to this project will be documented in this file. The project
is experimental until 1.0; APIs may change between releases.

## [0.2.0] - 2026-12-30

- Added adaptive layout helpers (`AdaptiveGrid`, `LayoutConstraints`), Relay
  shared-element transitions, `SpringOverscroll` edge resistance, and the
  expanded effects and motion APIs. The previous `SharedElement*` imports
  remain valid.
- Restored the four glass materials — Frost, Clear Frost, Soft Prism and Prism —
  with their original live backdrop optics, tint and rim treatments. The Glass
  studio compares all five with Bottom bar (default), Control, Toolbar and Menu
  samples over a contrast chart, a page backdrop or a photograph, and keeps the
  interactive Glass buttons.
- Added adaptive frosted **Opal** glass: a heavy blur and desaturated backdrop
  under a milky glaze that lifts to cool pearl over light content, deepens to
  translucent navy over dark content even in a light theme, and keeps a muted
  version of the ambient hue over color. The Glass studio opens on a Bottom
  bar navigation capsule that shows the adaptation from dark artwork to light
  rows. Dark-theme rim and stroke contrast now keep the glass edge readable on
  black backgrounds while light-theme edges are unchanged.
- Glass reveals are clear from the first frame: with a live renderer the frame
  fill starts transparent instead of flashing an opaque card. The filtered
  backdrop and rim join once the surface is mostly grown and leave before it
  shrinks away, so dropdowns, popovers and toaster trays no longer show a stray
  glass bubble while opening or closing. The opaque fallback remains when no
  renderer is installed.
- Added the **Pearl** reveal for centered dialogs (spring scale from center,
  fading content and surface, source-anchored dialogs keep Droplet) and the
  **Tide** bottom-sheet presentation preset.
- Added the reusable **Buoyant** floating effect API for arbitrary widgets:
  glass/elevated surface, shadow, optional Vesper light and a subtle spring
  lift on hover or press. Existing widgets are unchanged.
- Added the reusable **Veil** edge-blur API for top and bottom bands, with
  transparent glass callbacks when a renderer is available, a gradient fallback
  otherwise, and an overlay layer that keeps working above open menus and
  sheets.
- Fixed the Android Showcase's soft-keyboard input. The Android example now
  ships an IME bridge (a transparent focusable editor view, an `InputConnection`
  forwarded through JNI into egui, and native-method registration from
  `android_main`), and the packaging script compiles and dexes the Java bridge.
  Composition keyboards such as Russian now type into Showcase fields; Latin
  text, Backspace, Done and switching fields were verified on an API 37
  emulator.

## [0.1.9] - 2026-11-24

- Added the interactive Temivu Showcase on GitHub Pages using the same egui
  app in WebAssembly.
- Updated the luminous loading indicator with a spinning orbit, staggered
  swaps across its center and soft bloom. The Showcase can scrub both swaps
  with its phase slider.

## [0.1.8] - 2026-11-24

- Added Clear Frost, a lighter diffuse glass preset that preserves more of the
  backdrop's color. Glass Studio compares all four presets over a moving scene.
- Refined the prism bevel with softer directional reflections, a narrow inner
  shade and sharper detail at the refracted edge. Vesper highlights are thinner.
- Reduced live backdrop filtering cost with half-resolution captures,
  screen-aligned sampling and reusable framebuffer storage.

## [0.1.7] - 2026-11-23

- Added reversible shared-element transitions for cards, dialogs, popovers,
  image viewers and panels. The spring carries velocity through retargeting
  and gesture release. Cached content travels inside a rounded mask.
- Added a six-dot luminous circular loading style and an interactive
  shared-element demo in Showcase.
- Notifications fade and defocus in place when dismissed or expired.
- Vesper adds light on contrasting fills and glass. Its highlight can follow
  a pointer across participating widgets and layers in the same viewport.
- Frost, Soft Prism and Prism sample the live backdrop on a stable framebuffer
  grid while the content or glass surface moves.

## [0.1.6] - 2026-11-13

- Refined Frost, Soft Prism and Prism with smooth backdrop filtering and
  distinct optical treatments. Multiple materials can share a frame or nest.
- Updated Glass Studio with a shared photographic backdrop and elastic
  samples. Added the reusable `motion::ElasticDrag` API.
- Improved page-edge bounce for touch and trackpads, and added slide selection
  for menu rows and button groups.
- Made Vesper's contact light easier to see on pale surfaces.

## [0.1.5] - 2026-11-13

- Updated egui, eframe, and egui_kittest to 0.37.0.
- Showcase pages use elastic scrolling on touchscreens. Pulling past either edge
  increases resistance, and the page springs back when released. Reduced motion
  disables edge bounce and inertial coasting.
- Added downloadable Showcase previews for Android, Linux, Windows, and macOS.

## [0.1.4] - 2026-11-13

- Unified spring, tween, and inertial motion under typed animation tracks.
- Added analytical support for all three damping regimes, velocity-preserving
  spring retargeting, six presets, and a shared motion role vocabulary.
- Aligned lighting, progress indicators, accordion reveal, and notification
  action feedback with the shared motion system.
- Added a Motion Lab, mathematical and interaction regressions, and a
  reproducible headless benchmark.

## [0.1.3] - 2026-11-12

- Improved Vesper contrast on pale surfaces and maintained pointer and touch
  feedback throughout a hold. Nearby light can be disabled separately.
- Added reusable effect surfaces, configurable Droplet and press primitives,
  and spring-driven foreground placement for custom egui content.
- Added Soft Prism alongside Prism, refined Frost, and made the glass samples
  draggable with adjustable tint, blur, refraction, and rim.
- Refined safe-area navigation, focus outlines, calendar and time controls,
  paging, and multilingual display in Showcase.

## [0.1.2] - 2026-11-07

- Notification previews show a `+N` count for entries beyond the preview limit.
  The notification center lists the full queue and supports individual dismissal
  and clearing multiple entries.
- Notification cards and the center adapt to desktop and touch layouts. Short
  messages keep the center compact.
- Bottom sheets float above the viewport with rounded corners and clearance for
  keyboard focus rings.
- Droplet returns to the latest point on the trigger when a second press closes
  an anchored popup. Single-line fields center text and hints vertically.

## [0.1.1] - 2026-11-07

- Droplet opens and closes anchored popovers and dialogs at the point where the
  trigger was clicked or tapped. Keyboard activation starts at the center.
- Showcase pages switch immediately. Search keeps its stretch on opening and
  closes into a round button while the text and close icon fade out.
- Calendar navigation, date fields, notification cards and bottom sheets
  adapt to narrow viewports. The sheet supports drag dismissal.
- The Android Showcase can be built for ARM64 and x86-64.

## [0.1.0] - 2026-11-05

### Added

- Spring-based press feedback, shape transitions and shared-source navigation
  animations. Bloom and Droplet provide two opening and closing motion presets.
- Responsive drawer and floating navigation, a floating bottom bar with
  press-and-drag selection, and an interactive widget catalog in the showcase.
- Video player controls for seeking, volume, playback speed and fullscreen.
  The optional Linux showcase includes a local GStreamer playback backend, a
  file chooser and keyboard submission of local paths.
- Segments, a quantity stepper, directional controls and circular progress.

### Changed

- The showcase defaults to monochrome light and dark themes. Mint remains an
  opt-in preset.
- Reworked controls, calendar and date inputs, collection and paging layouts,
  tabs, dialogs and other overlay surfaces for more consistent spacing and motion.
- Refreshed the English documentation, identity and showcase media.
- Retired the development Harness from the active source tree. The first release
  and its historical source remain available under the original tag.

### Verification scope

- Native showcase verified on Linux. Web, mobile and manual screen-reader
  validation remain open.
- The three informational Linux accessibility dependency advisories remain open.
  See [dependency advisories](docs/DEPENDENCY_ADVISORIES.md).

## [0.0.0] - 2026-11-01

### Added

- First public snapshot of the experimental Temivu library.
- All 44 upstream Forui widget modules ported (47 first-party widget modules, including MultiSelect, RangeSlider and Toaster) and a neutral design-token theme
  (light, dark, touch scale, reduced motion, opt-in high contrast).
- Localization infrastructure generated from 113 upstream ARB files (37 messages).
- Five-page native `showcase` demo covering every component family.
- 402 Rust tests including `egui_kittest` interaction and accessibility tests,
  deterministic date/time logic, and theme contrast checks.
- Reviewed light/dark component baselines and an off-screen visual-review helper.
- Documentation for components, coverage, accessibility, migration, visual parity
  and dependency advisories.
- GitHub Actions workflows for quality, CodeQL and secret scanning.

### Known issues

- Visual and behavioural parity with upstream Forui is not proven.
- Accessibility has automated coverage only; no manual screen-reader audit.
- Overlay animations, gestures and parts of localization/localization formats are
  incomplete.
- `cargo-deny` reports three informational unmaintained advisories in the optional
  Linux accessibility chain; no compatible replacement is currently available.

[0.0.0]: https://github.com/kappyra/temivu/releases/tag/v0.0.0
[0.1.0]: https://github.com/kappyra/temivu/releases/tag/v0.1.0
[0.1.1]: https://github.com/kappyra/temivu/releases/tag/v0.1.1
[0.1.2]: https://github.com/kappyra/temivu/releases/tag/v0.1.2
[0.1.3]: https://github.com/kappyra/temivu/releases/tag/v0.1.3
[0.1.4]: https://github.com/kappyra/temivu/releases/tag/v0.1.4
