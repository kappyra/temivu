# Glass surfaces

Enable **Glass surfaces** on the Showcase Overview to choose the material used
by navigation and overlays. **Glass studio** compares all five presets. It
opens on the **Bottom bar** sample: a floating five-item navigation capsule
over a page with a dark media band above light rows, so each material can be
seen adapting from dark artwork to light content. **Control**, **Toolbar** and
**Menu** samples use the contrast chart; **Use photo** switches to the
photograph instead, and **Move backdrop** pans the scene behind all five
surfaces. Drag a sample to move its lens, or focus it and use the arrow keys.

- **Frost** diffuses fine details under an even matte tint and a fine outline.
- **Clear Frost** keeps more of the backdrop's color and silhouette under a
  lighter tint, inspired by translucent Android panels. Both frost presets
  use even diffusion. [Android window blurs](https://source.android.com/docs/core/display/window-blurs) · [Android 17 compositor source](https://android.googlesource.com/platform/frameworks/native/+/android17-release/libs/renderengine/skia/SkiaRenderEngine.cpp)
- **Soft Prism** softens high-contrast detail across the face and uses a gently
  refracting bevel. Showcase selects this preset when glass is first enabled.
- **Prism** keeps the clearer center and stronger refraction. Both prism
  presets add a thin, directional reflection over a shaded inner edge. The
  sharp and diffuse samples come from the same frame. [iOS lensing](https://developer.apple.com/videos/play/wwdc2025/219/?time=89) · [iOS 27 material refinements](https://developer.apple.com/videos/play/wwdc2026/102/?time=1363)
- **Opal** is adaptive frosted glass. The live renderer blurs the backdrop
  heavily and desaturates it into a milky haze: light content lifts to a cool
  pearl, dark content deepens into translucent navy (even in a light theme),
  and colored content keeps a muted version of its own hue under that glaze.
  The frame fill adds only a faint theme glaze at the default tint and
  densifies as **Glass tint** rises. Without a live renderer it falls back to
  static cool pearl (light) or deep navy (dark). The adaptation happens in the
  live shader, so it changes immediately as content moves behind the surface.

**Glass tint** controls the strength of the surface color. **Optical settings**
adjust blur, refraction and rim visibility for the chosen preset. High contrast
uses opaque surfaces.

On dark and black backdrops the glass edge stays readable: dark themes raise
the frame stroke contrast for every glass surface and add a rim sheen with a
fine all-around hairline to surfaces drawn through `Glass::paint`,
`Glass::show`, the floating navigation and overlay transitions (dialog,
sheet, popover, toast). Light-theme edges keep their existing, quieter values.

The Showcase OpenGL renderer captures the visible region drawn so far in
each frame, with padding for blur and refraction. When the region permits it,
the copy starts at half resolution. Odd bounds and drivers that reject
scaled copies use an exact shader reduction with the same sampling grid.
Two separable Gaussian passes run at the selected lower resolution. The
renderer reuses three textures, grows storage in blocks, and samples sharp
and blurred detail in screen coordinates as the backdrop scrolls or the
surface moves. Foreground text and controls draw on top of the glass.

The floating navigation adds a soft scroll-edge fade through the viewport edge
and uses a wider vertical blur. During a Droplet transition, the optical mask
follows the animated bounds and corners. With a live renderer, the frame fill,
stroke and shadow ramp from transparent from the first frame, so there is no
opaque white flash before the glass arrives. The filtered backdrop and rim join
once the surface is mostly grown and leave before a closing popup shrinks back
into its trigger, which keeps small dropdown/popover transitions from showing a
free-floating glass bubble. Without a renderer, the solid fallback remains.
Closing fades the glass out with the same material.

```rust
use temivu::{Glass, GlassTuning};

fn configure_glass(ctx: &egui::Context) {
    let glass = Glass::opal()
        .with_tint(0.24)
        .with_tuning(GlassTuning { blur: 1.6, refraction: 0.55, rim: 0.4 });
    Glass::set_context(ctx, Some(glass));
}
```

Use `Glass::frost()`, `Glass::clear_frost()`, `Glass::soft_prism()` and
`Glass::prism()` or `Glass::opal()` on individual surfaces. Clear Frost uses
`GlassMode::Frost` with its own tint and tuning, and Opal uses
`GlassMode::Opal` with its adaptive live shader, so an existing renderer can
handle both through the same callback. Nest glass surfaces to sample the outer
material beneath the inner one.

```rust
use temivu::{Glass, GlassProfile, Theme};

fn mixer(ui: &mut egui::Ui, theme: &Theme) {
    let panel = egui::Frame::new()
        .fill(theme.card)
        .inner_margin(16)
        .corner_radius(20);
    let control = egui::Frame::new()
        .fill(theme.card)
        .inner_margin(10)
        .corner_radius(16);
    Glass::frost().show(ui, theme, panel, GlassProfile::Floating, |ui| {
        Glass::prism().show(ui, theme, control, GlassProfile::Floating, |ui| {
            ui.label("Volume");
        });
        Glass::soft_prism().show(ui, theme, control, GlassProfile::Floating, |ui| {
            ui.label("Balance");
        });
    });
}
```

Install a `GlassRenderer` to sample the live scene. Pass `None` to
`Glass::set_context` to turn glass off. In a renderer adapter, use
`region.with_paint_bounds(info.viewport)` to follow egui's final callback
bounds when an overlay translates or scales. Without a live adapter, floating
transitions use the base fill and stationary navigation uses a denser
translucent surface. When you supply a `GlassBackdrop` texture to
`Glass::paint`, its filtering comes from the supplied texture. Refraction,
tint and rim settings still apply to that texture-based fallback.

For custom glass widgets, combine `.glass(Some(material))` and `.lighting(Some(style))`
on `EffectSurface`. For manually painted glass, use `Vesper::paint_on_surface`
with `LightSurface::Glass` after the glass and before text or icons.

Use `Button::new("Open", theme).glass(Some(Glass::prism()))` for an interactive
Glass button. It inherits the context's Vesper style or uses `Vesper::subtle()`.
Pass `.lighting(Some(style))` to tune it per button or `.lighting(None)` to turn
it off. The highlight follows hover and press beneath the label, and the light
can spill onto nearby surfaces. Showcase → Glass studio → Glass buttons lets
you try the same interaction with all five materials. Start the native Showcase
at the studio with `cargo run --example showcase --features demo -- --glass-studio`.
