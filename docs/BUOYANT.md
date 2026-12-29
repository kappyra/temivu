# Buoyant: floating glass and elevated surfaces

`Buoyant` frames arbitrary egui content in a floating glass or elevated card.
It adds a soft shadow, a light outline and an optional spring lift on hover and
press. It is the reusable floating-effect API (`T4` in
[`EFFECTS_PLAN.md`](EFFECTS_PLAN.md)); the name **Buoyant** is the fixed public
name for the effect. Existing widgets are not changed: wrap a text field, a
button, a row of controls or any other `FnOnce(&mut Ui) -> R` content.

`Buoyant` is an inline container. To float over a list or the rest of the page,
place it in an `egui::Area` or another overlay. For an open/close entrance with
a spring offset, use [`FloatingMotion`](FLOATING_SURFACES.md) around an
`EffectSurface`; `Buoyant` uses the same glass, lighting and frame materials for
surfaces that stay on screen.

## Quick start

```rust
use egui::{Id, Ui};
use temivu::{Buoyant, Glass, Theme, Vesper};

fn search_pill(ui: &mut Ui, theme: &Theme) {
    let response = Buoyant::new(Id::unique("search-pill"), theme)
        .glass(Some(Glass::soft_prism()))
        .lighting(Some(Vesper::subtle()))
        .pill()
        .padding(egui::Margin::symmetric(18, 10))
        .show(ui, |ui| {
            ui.label("Search");
        });
    // `response.inner` is the closure's value; `response.response` reports
    // hover for the surface itself.
    let _ = response;
}
```

The surface is intended to wrap ordinary content. Child buttons, text fields
and drag targets keep responding exactly as they would without it:

```rust
use egui::{Id, Ui};
use temivu::{Buoyant, Glass, Theme};

fn search_field(ui: &mut Ui, theme: &Theme, query: &mut String) -> bool {
    let response = Buoyant::new(Id::unique("search-field"), theme)
        .glass(Some(Glass::frost()))
        .pill()
        .show(ui, |ui| {
            ui.add(egui::TextEdit::singleline(query).hint_text("Search"));
            ui.button("Go").clicked()
        });
    response.inner
}
```

## Float over content

Anchor the surface in a foreground area and give it a stable `Id`:

```rust
use egui::{Align2, Area, Id, Order, Ui};
use temivu::{Buoyant, Glass, Theme};

fn floating_bar(ctx: &egui::Context, theme: &Theme) {
    Area::new(Id::unique("floating-bar"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, egui::vec2(0.0, -20.0))
        .show(ctx, |ui| {
            Buoyant::new(Id::unique("floating-bar/surface"), theme)
                .glass(Some(Glass::clear_frost()))
                .pill()
                .padding(egui::Margin::symmetric(18, 10))
                .show(ui, |ui| {
                    ui.label("Ready when you are");
                });
        });
}
```

The `Id` keys the hover/press springs and the remembered bounds used to observe
the pointer. Keep it stable across frames and unique within the parent UI. The
surface's own `show` allocates inline space; the `Area` owns placement, order
and overlay input.

## Public API

| Method | Default | Effect |
| --- | --- | --- |
| `Buoyant::new(id, theme)` | — | Start a surface with a stable `egui::Id` and the theme it follows. |
| `.glass(Option<Glass>)` | context glass, else solid | Use an explicit material; `None` forces the solid surface. |
| `.glass_profile(GlassProfile)` | `Floating` | Send `Floating` or `Dock` backdrop treatment to the renderer. |
| `.lighting(Option<Vesper>)` | context light, else `subtle()` on glass | Use an explicit light; `None` turns lighting off. |
| `.radius(f32)` | `22.0` | Corner radius in logical points (`0..=255`). |
| `.pill()` | — | Fully rounded, capsule-like ends, clamped by the surface height. |
| `.padding(impl Into<Margin>)` | `12` | Inset between the edge and the wrapped content. |
| `.shadow(impl Into<Option<Shadow>>)` | soft theme shadow | Set the resting shadow; `None` removes it. |
| `.lift(f32)` | `2.0` | Upward travel in logical points at full hover (`0..=12`); `0.0` disables the lift. |
| `.show(ui, content)` | — | Draw the surface and return `InnerResponse<R>`. |

`show` returns the content's value in `InnerResponse::inner` and the surface's
hover-only response in `InnerResponse::response`. The surface response reports
hover; it does not click, drag or take focus. `content` runs exactly once.

## Glass and lighting resolution

When `.glass(...)` is not called, `Buoyant` follows `Glass::context(ctx)`.
When no context material is set, it draws a solid elevated card (theme card
fill, theme border, soft shadow). Calling `.glass(None)` always opts out, even
when the context provides glass.

Live blur and refraction require a `GlassRenderer` installed with
`Glass::set_renderer`. Without one, a glass material falls back to its tinted
fill: the surface stays legible instead of sampling the backdrop. Set context
glass once and let each surface choose its material:

```rust
use egui::{Id, Ui};
use temivu::{Buoyant, Glass, GlassProfile, Theme};

fn configure_and_draw(ui: &mut Ui, theme: &Theme) {
    Glass::set_context(ui.ctx(), Some(Glass::soft_prism()));
    Buoyant::new(Id::unique("dock-pill"), theme)
        .glass_profile(GlassProfile::Dock)
        .pill()
        .show(ui, |ui| ui.label("Docked over the list"));
}
```

The lift is a paint-only transform, so a custom renderer should follow
`region.with_paint_bounds(info.viewport)` when it samples the backdrop, just
as it should for any translated or scaled overlay. The Showcase renderer uses
this call; a renderer that ignores it would keep sampling the resting rect
while the surface is lifted.

When `.lighting(...)` is not called, `Buoyant` inherits `Vesper::context(ctx)`.
If the context has no light and the surface uses glass, it uses
`Vesper::subtle()`. Pass `.lighting(None)` to keep the surface unlit, or pass a
style such as `Vesper::expressive()` for a stronger highlight. Lighting moves
with the same paint-only lift as the surface and can still use Vesper spill.

## Lift, shadow and motion

With motion enabled, hovering starts a spring that lifts the surface and
slightly scales it up; pressing while hovering lifts a little further, scales
it down slightly and deepens the shadow again. The default 2 pt travel is
deliberately small: the card should feel buoyant, not jump. Releasing lets the
spring settle back to rest. The shadow's configured blur, downward offset and
opacity grow with the same phase.

The lift is a **paint-only visual transform**: layout, focus, hit areas and
child interactions stay at their resting position. Clicking the lifted button
works because its hit area did not move, and the frame never competes with the
child for the click. Hover and press are read from the previous frame's bounds
so the shadow can be deepened in the same frame as the transform; a surface
that first appears under an already-resting pointer settles into its lift on
the following frame. If layout moves under a stationary pointer, the lift
catches up on the next frame as well.

Reduced motion is respected strictly. When `Theme::motion.reduced_motion` is
set, the animation master switch is off, or egui's animation time is zero, the
lift is disabled completely: the surface stays at its resting position and
shadow. This is the same `Theme::motion.animations_enabled(ctx)` check used by
the rest of the library, so one host setting covers every surface.

Disable the lift per surface while keeping the elevation with `.lift(0.0)`.

## Styling notes

- Defaults are a 22 pt card radius, 12 pt padding, a soft shadow (offset
  `[0, 8]`, blur `28`, theme-dependent alpha) and a 2 pt hover travel. They are
  chosen to sit next to Temivu's cards and floating navigation.
- `.pill()` uses the largest representable radius; egui clamps it to half of
  the shorter side, so a narrow row becomes a capsule and a tall card stays a
  rounded rectangle.
- `.shadow(...)` accepts either a `Shadow` or an `Option<Shadow>`; the lift
  deepens whatever shadow is configured. `.shadow(None)` removes it entirely.
- `.radius(f32::NAN)` restores the default radius. Negative values produce
  square corners, and non-finite positive values behave like `.pill()`.
- Padding accepts anything that converts to `egui::Margin`, for example
  `12`, `12.0`, `Margin::symmetric(18, 10)` or a `Vec2`.

## Relationship to EffectSurface

`Buoyant` is a thin, reusable layer over `EffectSurface`: it builds the themed
frame, resolves glass and lighting, wraps the content, then adds the hover/press
spring and its visual transform. If you need a custom frame, a fade-out
snapshot, or manual lighting placement, use `EffectSurface` directly. The two
share the same glass callback, renderer fallback and Vesper behavior, so a
`Buoyant` surface and an `EffectSurface` look consistent when they sit next to
each other.
