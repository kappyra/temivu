# Effects for custom widgets

Import the effect you need from `temivu::effects`. Keep application state and input handling in your egui widget. Sample each animation with a stable ID, then use its phase or geometry to draw your widget. Reserve paint slots before drawing content when an effect belongs underneath the label or icon.

`MotionSettings` sets the host's pacing and reduced-motion preference. Effects that use a `Theme` inherit its motion settings. `MotionTrack` also accepts the settings directly and supplies the current value and velocity. A track can follow a gesture, then continue with a `Spring`, a `Tween`, or a `Decay`.

## Inventory

| Effect | API for custom widgets | Where Temivu uses it |
| --- | --- | --- |
| Spring, easing, tween, decay and timed cycles | `MotionTrack`, `MotionSpec`, `Spring`, `SpringPreset`, `Tween`, `Decay`, `Easing`, `MotionRole`, `cycle`, `spring_f32`, `animate_f32` | Shared timing for controls and overlays. The track can animate scalar, vector, array, or caller-defined values. |
| Hover, selection, focus, validation and attention | `animate_bool`, `spring_bool`, `MotionTrack` | Button fill and slide attention, menu rows, checkbox marks, radio dots, Switch thumb, TextField focus and validation, slider thumb, Item and combo chevrons, sidebar disclosure, resizable grip, video affordances and volume waves. |
| Press, elastic drag and sliding selection | `press_amount`, `press`, `press_scale`, `press_corners`, `press_shape`, `scale_around`, `ElasticDrag`, `SlideSelect` | Button scale and corner deformation, directional controls, group drag selection, and elastic Showcase previews. |
| Indicators and discrete navigation | `spring_f32`, `spring_size`, `label_reel`, `MotionTrack` | Moving selection in Tabs, FloatingNavigation, Pagination and Calendar. Label travel in the quantity stepper, layout toggle and toggle button. |
| Content and chrome reveal | `MotionRole::Feedback.tween`, `animate_bool`, `Easing` and `Ui::multiply_opacity` | Accordion content, inline search text and icons, and Toaster container and queue actions. |
| Backdrop blur, refraction and reflection | `Glass`, `GlassTuning`, `GlassProfile`, `GlassBackdrop`, `GlassRenderer`, `EffectSurface` | Frost, Clear Frost, Soft Prism, Prism and adaptive Opal. The frame starts transparent instead of flashing a solid fill; the live backdrop and rim join once the surface is mostly formed and fade out before it shrinks away. The dock profile also supplies a scroll-edge treatment in the Showcase renderer. |
| Floating surfaces and edge blur | `Buoyant`, `Veil` | `Buoyant` wraps arbitrary content in a floating glass/elevated surface with an optional hover/press lift; `Veil` blurs top and/or bottom edge bands over scrolling content, including open menus. |
| Vesper lighting | `Vesper`, `LightEffects`, `LightTracking`, `LightQuality`, `LightSpill`, `LightSurface` | Follower, contour, scatter, flow, motes, depth and cross-surface spill. `interactive_shape_for` gives you a paint slot. `receive_on_surface` and `paint_at_on_surface` accept custom geometry. |
| Source-connected morph and reveals | `Droplet`, `DropletAnchor`, `LiquidStyle`, `SurfaceTransition` | Droplet and Bloom for popovers, action and navigation menus, Select, MultiSelect, date fields, time fields and tooltips. Centered dialogs reveal with Pearl; source-anchored dialogs keep Droplet. Sheets default to Tide (bottom travel, Bloom-like slide), and Toast uses a Droplet entrance. Explicit `.liquid(...)` and an explicit context default take precedence over widget defaults. |
| Joining surfaces and resizing | `DropletGroup`, `DropletPart`, `droplet_part_rect`, `DropletResize`, `paint_tapered_capsule`, `spring_size` | Joining and separating controls in the stepper and Showcase, expanding composite selections and search, and animated panel sizes. |
| Shared geometry and content transition | `Relay`, `RelayEndpoint`, `RelayDrive`, `RelayPose`, `RelaySnapshot`, `RelayStyle` | The same source can become a dialog, image viewer, popover, or panel. Covers reversible spring motion, aspect-ratio fitting, corner clipping, and through or cross fades. |
| Page and floating travel | `PageTransition`, `FloatingMotion::lift`, `FloatingMotion::flight` | Anchored page opening and closing, sibling page transitions, and safe-area-constrained floating content. |
| Exit fade and defocus | `FadeOut`, `FadeOutState::show`, `EffectSurface::show_with_fade` | Notification dismissal and custom surfaces. Snapshots keep the last paint available during exit, including a live outer glass material when configured with `EffectSurface`. |
| Progress and loading | `Progress::paint`, `CircularProgress::paint`, `CircularLoading`, `SpinnerStyle`, `loading_phase` | Animated linear fill, indeterminate linear sweep, rotating arc and luminous dots. The dots use a brightness wave, halo, and two swaps of orbit direction over the full cycle. |
| Scroll-edge resistance | `SpringOverscroll::show`, `show_viewport`, `displacement`, `rubber_band` | Scroll content springs back into range after a touch drag or trackpad gesture. The same limit applies on either axis. |

Immediate hover and focus indicators use egui responses and ordinary paint. Keyboard-driven scrolling in the menus and dock delegates to egui's scroll animation. Playback time, toast timeouts and layout repaints belong to their host widgets. The Showcase backdrop pan, upload timer and lighting sweep supply changing input to the same Glass, progress and Vesper paint APIs.

## Paint a custom overlay

```rust
use egui::{Frame, Rect, Ui};
use temivu::{Theme, effects::{Droplet, DropletAnchor}};

fn paint_overlay(ui: &Ui, theme: &Theme, anchor: DropletAnchor, target: Rect, open: bool) {
    let drop = Droplet::new(ui.make_persistent_id("details"));
    let phase = drop.sample(ui.ctx(), open, theme);
    let frame = Frame::new().fill(theme.card).corner_radius(18);
    drop.paint(ui.painter(), anchor, target, phase, frame);
    if let Some((body, _)) = drop.body(anchor, target, phase, frame) {
        ui.painter().with_clip_rect(body).text(
            body.center(), egui::Align2::CENTER_CENTER, "Details",
            egui::FontId::proportional(14.0), theme.foreground,
        );
    }
}
```

Keep calling `sample` during exit. For manual gestures, supply your own phase to the paint helpers. Keep widget metadata and focus on the response for the live content. See [Glass](GLASS.md), [Vesper](VESPER.md), [Droplet](LIQUID_MOTION.md), [Relay](SHARED_ELEMENT.md) and [motion tracks](MOTION.md).
