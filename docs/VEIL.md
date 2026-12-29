# Veil — edge blur

`Veil` blurs the content painted beneath a band along the top and/or bottom
edge of the viewport (or of any rectangle). It is the reusable form of the
edge treatment used by apps to keep scrolling content legible under a status
area, a header or a floating dock. Open menus, popovers and sheets can sit
under the band too, so the blur keeps working while an overlay is open.

A veil is **paint-only**. It reserves no layout space, creates no widgets,
takes no focus and registers no hit-test rectangles. Clicks, drags, hovers and
scroll gestures pass through the band to whatever is painted below it.

```rust
use temivu::veil::Veil;
use temivu::Theme;

fn frame(ctx: &egui::Context, theme: &Theme) {
    // ... panels, scrolling content, open menus and sheets ...
    Veil::new(theme)
        .top(84.0)
        .bottom(72.0)
        .strength(0.96)
        .softness(28.0)
        .paint_overlay(ctx);
}
```

## What it paints

With a live `GlassRenderer` installed, each band is painted through the
existing glass callback path:

- `GlassMode::Frost` with `GlassProfile::Dock` and a blur multiplier of `2.0`
  (the strongest the glass tuning supports);
- tint `0.0`, refraction `0.0`, rim `0.0`;
- no frame, fill, stroke, shadow or rim shape — only transparent
  `GlassRegion` callbacks, so the filtered backdrop replaces the raw pixels
  underneath.

Without a renderer (no `GlassRenderer`, or `available()` returns `false`),
each band falls back to a vertical gradient scrim built from
`Theme::background`. It starts at `strength * scrim` opacity on the outer
edge, stays solid for the non-feathered part of the band, then fades to zero
at the inner edge. The fallback is a soft fade, not a blur; it keeps the
background colour so raw content does not end on a hard cut.

## Layers and call order

### Viewport bands above menus and sheets: `paint_overlay`

`paint_overlay(ctx)` paints into a shared overlay layer:

```text
LayerId::new(order, Id::unique("temivu-veil-overlay"))
```

The default `order` is `egui::Order::Foreground`. The layer is not an egui
`Area`, so egui drains it **after** every `Area` of that order. Menus,
popovers, context menus, dialogs, modals, sheets and toasts that live in
`Order::Foreground` are therefore already beneath the veil, and the band
blurs them as well as the app content. Tooltips (`Order::Tooltip`) stay above
the default veil and remain crisp.

Recommended frame order:

1. Draw the panels and scrolling content.
2. Draw or let Temivu present menus, sheets and dialogs as usual.
3. Call `paint_overlay(ctx)` once, at the end of the frame.

Calling `paint_overlay` earlier in the same frame also works — layer draining
does not depend on when the layer was first painted — but ending the frame
keeps the intent obvious and leaves tooltips above the band. The veil adds
nothing to the interaction graph, so menu rows, buttons and fields inside the
band keep receiving clicks and focus.

`order` is configurable for other stacking needs:

| `order` | Veil sits… | Use when |
| --- | --- | --- |
| `Order::Foreground` (default) | above foreground menus, sheets and dialogs; below tooltips | viewport edge bands that should cover open overlays |
| `Order::Tooltip` | above tooltips as well | the band must dominate every overlay |
| `Order::Middle` | above background panels and middle areas, below foreground menus, sheets and header areas | foreground bars and menus should stay crisp above the band |
| `Order::Background` | not recommended — ordering among non-area background layers is not stable | — |

If a control must stay crisp **above** a default foreground veil, keep it
outside the band, or place it in a layer above the veil (for example an
`Area` in `Order::Tooltip`), or use the inline API in the layer that owns the
bar. The band always covers the full width of its container; it does not
guess where your header widgets are.

### One layer at a time: `paint`

`paint(ui)` draws into `ui`'s current layer. Use it after the content it
should blur and before any crisp content that should sit on top of it:

```rust
# use temivu::veil::Veil;
# use temivu::Theme;
# fn content(ui: &mut egui::Ui, theme: &Theme) {
// Inside the layer that contains the scrolling content:
// ... scrolling content ...
Veil::new(theme).top(72.0).paint(ui);
// ... header controls drawn here stay crisp ...
# }
```

`paint` never raises the band above other layers. A band painted in a panel
only blurs content painted earlier in that panel's layer; menus in the
foreground are not affected. Use `paint_overlay` for viewport bands.

### Veil then content: `show`

`show(ui, add)` is the inline convenience form: it calls `paint(ui)`, then
runs `add` in a child scope and returns its `InnerResponse`. Use it inside an
overlay area, or after the content of the current layer, when the band's own
controls should stay crisp:

```rust
# use temivu::veil::Veil;
# use temivu::Theme;
# fn header(ui: &mut egui::Ui, theme: &Theme) {
// The scrolling content was painted earlier in this layer.
let response = Veil::new(theme).top(72.0).show(ui, |ui| {
    ui.horizontal(|ui| {
        ui.heading("Inbox");
        // ... header buttons ...
    });
});
# let _ = response;
# }
```

`show` is inline only. For viewport bands that must also cover open menus and
sheets, call `paint_overlay` once at the end of the frame as well.

### A rectangle instead of the viewport: `rect`

By default the bands attach to the full viewport. `rect(rect)` attaches them
to another rectangle, for example a sheet, card or side panel:

```rust
# use temivu::veil::Veil;
# use temivu::Theme;
# fn sheet(ui: &egui::Ui, theme: &Theme, sheet: egui::Rect) {
let veil = Veil::new(theme)
    .rect(sheet)
    .top(56.0)
    .bottom(56.0);
// Inline inside the layer that painted the sheet body:
veil.paint(ui);
// Or, from a context and a higher layer:
// veil.paint_overlay(ui.ctx());
# }
```

The rectangle is intersected with the viewport, and every painted piece is
clipped to the viewport and to the current clip rectangle. An empty or
non-finite rectangle paints nothing.

## API

| Method | Meaning |
| --- | --- |
| `Veil::new(theme)` | Create a veil with no bands. Defaults: strength `1.0`, softness `28.0` points, fallback scrim `0.85`, viewport rect, `Order::Foreground`. |
| `.top(height)` | Top band height in points. |
| `.bottom(height)` | Bottom band height in points. |
| `.strength(value)` | Blur strength in `0.0..=1.0`; also scales the fallback scrim. The renderer gets `strength * painter.opacity()`. |
| `.softness(points)` | Width of the feathered edge in points, measured from the inner edge of the band. `0.0` gives a hard edge. Clamped to the band height. |
| `.scrim(opacity)` | Opacity of the fallback gradient at the outer edge, `0.0..=1.0`. Renderer path is unaffected. |
| `.rect(rect)` | Attach the bands to a rectangle instead of the viewport. |
| `.order(order)` | Layer order used by `paint_overlay`. |
| `.paint(ui)` | Paint in `ui`'s current layer, after the content to blur. |
| `.paint_overlay(ctx)` | Paint in the shared overlay layer above foreground menus/sheets. |
| `.show(ui, add)` | Inline `paint` followed by `add` on top of the veil; returns `InnerResponse<R>`. |

Invalid input is sanitised rather than panicking: negative, zero and
non-finite heights disable the band; non-finite or out-of-range strength,
softness and scrim clamp to `0.0`; heights larger than the container clamp to
the full container height. When the top and bottom bands together exceed the
container they overlap and their callbacks stack.

## Soft edge

The existing glass shader has one strength per region, so a per-pixel gradient
mask would require a shader change. Instead the feather is built from stacked
strips:

- The outer `height - softness` points of a band are one callback at full
  strength.
- The `softness` points next to the inner edge are up to four strips whose
  strength steps down towards the inner side (for four strips: `0.875`,
  `0.625`, `0.375` and `0.125` of the band's strength). The blur content is
  identical in every strip; only the alpha blends towards the raw backdrop.

Each feather strip has to be at least four points tall, because a
`GlassRegion` smaller than four points is rejected. The strip count therefore
adapts to the feather width: 24 points use four 6-point strips, 10 points use
two 5-point strips, and 4 points use one strip. A `softness` under four points
is treated as a hard edge on the live renderer path. The fallback gradient is
independent of this limit and always ramps over the full softness span with
six smooth interpolation rows.

This gives a progressive falloff with no shader or renderer changes.

Because the mask is rectangular, the falloff is vertical only: the band has
no rounded inner corners. On very high-contrast content the four alpha steps
can be barely visible. Use a larger `softness`, or a lower `strength`, if the
edge needs to be quieter.

## Performance

With a live renderer, each band costs one glass callback for the solid part
plus up to four for the soft edge (`softness >= 4`). Every callback makes the
renderer capture and filter its strip, so a top and a bottom band with a soft
edge can mean ten filter passes per frame. Keep bands only as tall as they
need to be, call `paint_overlay` once per frame, and use `softness(0.0)` for
a cheap hard edge (one callback per band). The fallback path paints one mesh
per band and needs no renderer work.

All overlay veils share one layer, so multiple `Veil` instances (for example
separate top and bottom configurations) append their callbacks in call order.

## Interaction with Glass

`Veil` does not depend on `Glass::context` or the material chosen for
floating surfaces; it always asks for the transparent Frost/Dock treatment
described above. Install the renderer once per context as usual:

```rust
# use std::sync::Arc;
# use temivu::{Glass, GlassRegion, GlassRenderer};
# struct Renderer;
# impl GlassRenderer for Renderer {
#     fn callback(&self, region: GlassRegion) -> egui::PaintCallback {
#         egui::PaintCallback { rect: region.rect, callback: Arc::new(region) }
#     }
# }
# fn setup(ctx: &egui::Context) {
Glass::set_renderer(ctx, Some(Arc::new(Renderer)));
# }
```

A renderer that supports `GlassMode::Frost` and `GlassProfile::Dock` (the
Showcase OpenGL renderer does) will blur the bands. Renderers that ignore the
dock profile still blur; only the vertical blur radius changes. When the
renderer reports `available() == false`, the fallback gradient is used.

## Tests

`tests/veil.rs` covers:

- top and bottom Frost/Dock callbacks, transparent frame only, no visible
  fill/rim, solid plus feathered strip strengths and geometry, and strip-count
  adaptation for narrow softness;
- hard edges and strength scaling with painter opacity;
- the fallback gradient colour, outer/inner alpha and theme background hue;
- invalid, negative, non-finite, zero and empty-rectangle inputs;
- oversized bands clamped to the viewport, custom `rect` bounds and clipping
  to the current clip rectangle;
- `show` paint order (content below, veil, content above);
- overlay ordering above an open foreground menu (even when painted before
  the menu), below a foreground menu with `order(Order::Middle)`, and
  click-through for both menu buttons and plain content under a band.
