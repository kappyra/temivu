//! Reusable edge blur for the top and bottom of a viewport or any rectangle.
//!
//! [`Veil`] blurs the content painted *beneath* a band attached to the top
//! and/or bottom edge of its container. It is paint-only: it reserves no
//! layout space, registers no widgets, and never intercepts pointer input.
//!
//! With a live [`GlassRenderer`](crate::GlassRenderer) installed, each band
//! is painted through the existing glass callback path using the `Frost`
//! material, the [`GlassProfile::Dock`] profile and a strong blur. The veil
//! paints no frame, tint, stroke, rim or shadow, so only the filtered backdrop
//! is added. Without a renderer, the bands fall back to a soft gradient scrim
//! in [`Theme::background`], so raw content never shows through a hard edge.
//!
//! # Recommended call order
//!
//! For viewport bands that must stay visible while a menu, popover, dialog or
//! sheet is open, call [`Veil::paint_overlay`] once per frame, after the app
//! content and any open overlays have been submitted (the end of the frame is
//! the safest place):
//!
//! ```
//! use temivu::veil::Veil;
//! use temivu::Theme;
//!
//! fn frame(ctx: &egui::Context, theme: &Theme) {
//!     // ... draw app content, menus and sheets first ...
//!     Veil::new(theme).top(84.0).bottom(72.0).paint_overlay(ctx);
//! }
//! ```
//!
//! `paint_overlay` targets a paint layer in [`egui::Order::Foreground`] that
//! is appended after every foreground area, including the menus, popovers,
//! modals and sheets that egui and Temivu present there. It therefore blurs
//! them too instead of being hidden behind them. Call order within the frame
//! does not matter for that layer, but calling it at the end keeps the intent
//! obvious and lets tooltips (which live in [`egui::Order::Tooltip`]) stay
//! above the band. Use [`Veil::order`] to choose a different order.
//!
//! For a band that belongs to one layer only, call [`Veil::paint`] after the
//! content it should blur and before any crisp content that should sit on top
//! of it:
//!
//! ```
//! use temivu::veil::Veil;
//! use temivu::Theme;
//!
//! fn header_above_content(ui: &mut egui::Ui, theme: &Theme) {
//!     // ... draw the scrolling content first ...
//!     Veil::new(theme).top(72.0).paint(ui);
//!     // ... then draw the header controls, which stay crisp ...
//! }
//! ```
//!
//! [`Veil::show`] is the inline convenience form: it paints the veil and then
//! runs the supplied content on top of it in the current layer. It is useful
//! inside an overlay area whose own content should stay crisp.
//!
//! Bands attach to the full viewport by default. Use [`Veil::rect`] to attach
//! them to another rectangle (for example a sheet or a side panel); the
//! result is always clipped to the viewport and to the current clip rectangle.

use crate::Theme;
use crate::glass::{self, Glass, GlassMode, GlassProfile, GlassTuning};
use egui::{
    Context, Id, InnerResponse, LayerId, Order, Painter, Rect, Shape, Ui, epaint::CornerRadiusF32,
    pos2,
};

/// Number of alpha steps used to feather the soft edge of a band.
const SOFT_STEPS: usize = 4;
/// Minimum height of a feather strip. `Glass::region` rejects regions whose
/// smaller side is under four points, so narrow feathers use fewer strips.
const MIN_FEATHER_STRIP: f32 = 4.0;
/// Number of gradient rows used for the fallback scrim.
const FALLBACK_STEPS: usize = 6;
/// Layer id used by [`Veil::paint_overlay`]. The same layer is shared by all
/// overlay veils so their shapes keep a stable, namespaced home.
const OVERLAY_LAYER_ID: &str = "temivu-veil-overlay";
/// Default fallback scrim opacity at the outer edge of a band.
const DEFAULT_SCRIM: f32 = 0.85;
/// Default width of the feathered edge in points.
const DEFAULT_SOFTNESS: f32 = 28.0;

/// Builder and painter for top and bottom backdrop-blur bands.
///
/// A veil is paint-only and can be constructed every frame; it keeps no
/// state. Heights, softness and scrim opacity are in points and are sanitised
/// when set, so negative, non-finite or over-large values never panic.
///
/// The default material is `Frost` with the `Dock` profile, a blur multiplier
/// of `2.0` (the strongest the glass tuning supports), no refraction and no
/// rim. With a live renderer the band is emitted as one or more transparent
/// [`GlassRegion`](crate::GlassRegion) callbacks; without a renderer a
/// gradient in [`Theme::background`] is painted instead.
///
/// ```
/// use temivu::veil::Veil;
/// use temivu::Theme;
///
/// fn blur_edges(ctx: &egui::Context, theme: &Theme) {
///     Veil::new(theme)
///         .top(84.0)
///         .bottom(72.0)
///         .strength(0.96)
///         .softness(28.0)
///         .paint_overlay(ctx);
/// }
/// ```
pub struct Veil<'a> {
    theme: &'a Theme,
    top: f32,
    bottom: f32,
    strength: f32,
    softness: f32,
    scrim: f32,
    rect: Option<Rect>,
    order: Order,
}

impl<'a> Veil<'a> {
    /// Create a veil with no bands. Add them with [`Self::top`] and/or
    /// [`Self::bottom`]. The default strength is `1.0`, the default soft edge
    /// is `28` points, and the default fallback scrim is `0.85`.
    pub fn new(theme: &'a Theme) -> Self {
        Self {
            theme,
            top: 0.0,
            bottom: 0.0,
            strength: 1.0,
            softness: DEFAULT_SOFTNESS,
            scrim: DEFAULT_SCRIM,
            rect: None,
            order: Order::Foreground,
        }
    }

    /// Set the height of the top band in points. Negative and non-finite
    /// values disable the band. The band is clamped to its container.
    pub fn top(mut self, height: f32) -> Self {
        self.top = sanitize_extent(height);
        self
    }

    /// Set the height of the bottom band in points. Negative and non-finite
    /// values disable the band. The band is clamped to its container.
    pub fn bottom(mut self, height: f32) -> Self {
        self.bottom = sanitize_extent(height);
        self
    }

    /// Set the blur strength in `0.0..=1.0`. `1.0` replaces the backdrop with
    /// the filtered image; lower values blend the filtered image over the raw
    /// content. The fallback scrim is scaled by the same value. Values outside
    /// the range are clamped and non-finite values disable the veil.
    pub fn strength(mut self, strength: f32) -> Self {
        self.strength = if strength.is_finite() {
            strength.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    /// Set how far the band feathers before reaching full strength, in points.
    /// `0.0` gives a hard blur edge. The feather is clamped to the band height
    /// and non-finite or negative values are treated as `0.0`.
    ///
    /// With a renderer, the feather is approximated by up to four stacked
    /// strips whose strength steps down towards the inner edge. Each
    /// strip is at least four points tall (the glass region minimum), so a
    /// narrow feather uses fewer strips, and one under four points becomes a
    /// hard edge on the live path. Without a renderer the fallback gradient
    /// uses a smooth ramp over the same span.
    pub fn softness(mut self, softness: f32) -> Self {
        self.softness = sanitize_extent(softness);
        self
    }

    /// Set the opacity of the fallback gradient at the outer edge, in
    /// `0.0..=1.0`. This only affects the no-renderer fallback; the live
    /// renderer path is controlled by [`Self::strength`]. Defaults to `0.85`.
    pub fn scrim(mut self, opacity: f32) -> Self {
        self.scrim = if opacity.is_finite() {
            opacity.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    /// Attach the bands to `rect` instead of the full viewport. The rectangle
    /// is intersected with the viewport and the current clip rect at paint
    /// time; a non-finite or empty rectangle paints nothing.
    pub fn rect(mut self, rect: Rect) -> Self {
        self.rect = Some(rect);
        self
    }

    /// Choose the layer order used by [`Self::paint_overlay`]. Defaults to
    /// [`Order::Foreground`], which sits above menus, popovers, modals and
    /// sheets but below tooltips. [`Order::Tooltip`] also covers tooltips.
    /// The order only applies to the overlay layer; [`Self::paint`] and
    /// [`Self::show`] always use the current layer.
    pub fn order(mut self, order: Order) -> Self {
        self.order = order;
        self
    }

    /// Paint the bands into the current layer of `ui`.
    ///
    /// Use this after the content that should be blurred has been painted in
    /// this layer and before any crisp content that should sit on top of it.
    /// The bands attach to the viewport (or [`Self::rect`]) and are clipped to
    /// both the viewport and `ui`'s clip rectangle. Nothing is allocated and
    /// no interaction is registered.
    ///
    /// For bands that must cover open menus and sheets, prefer
    /// [`Self::paint_overlay`]; add [`Self::order`] with [`Order::Tooltip`]
    /// if the band should cover tooltips too.
    pub fn paint(&self, ui: &Ui) {
        let ctx = ui.ctx();
        let viewport = ctx.viewport_rect();
        let container = self.container(viewport);
        let clip = ui.clip_rect().intersect(container);
        if !container.is_positive() || !clip.is_positive() {
            return;
        }
        let painter = ui.painter().with_clip_rect(clip);
        self.paint_bands(&painter, container, clip);
    }

    /// Paint the bands into a shared overlay layer above foreground content.
    ///
    /// The layer lives in [`Self::order`] (default [`Order::Foreground`]) and
    /// is appended after the foreground areas of that order, so open menus,
    /// popovers, modals and sheets are already beneath it. Call once per frame
    /// with the viewport, at the end of the frame for clarity. Because the
    /// layer is not an interaction area and the veil is paint-only, input
    /// keeps reaching the widgets visible through the band.
    pub fn paint_overlay(&self, ctx: &Context) {
        let viewport = ctx.viewport_rect();
        let container = self.container(viewport);
        if !container.is_positive() {
            return;
        }
        let clip = container;
        let mut painter = ctx.layer_painter(LayerId::new(self.order, Id::unique(OVERLAY_LAYER_ID)));
        // Bands extend under OS bars and safe-area insets on purpose: they
        // belong to the physical viewport edge, not to the content area.
        painter.set_clip_rect(clip);
        self.paint_bands(&painter, container, clip);
    }

    /// Paint the veil and then run `add` on top of it in the current layer.
    ///
    /// The content is not blurred by this call; only what was painted beneath
    /// the bands is. Use it inside an overlay area, or after the content in the
    /// current layer has been painted, when the band's own controls should
    /// stay crisp. For viewport bands above menus and sheets, also call
    /// [`Self::paint_overlay`] at the end of the frame.
    pub fn show<R>(&self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        self.paint(ui);
        ui.scope(add)
    }

    fn container(&self, viewport: Rect) -> Rect {
        let container = self.rect.unwrap_or(viewport);
        if container.is_finite() {
            container.intersect(viewport)
        } else {
            Rect::NOTHING
        }
    }

    fn paint_bands(&self, painter: &Painter, container: Rect, clip: Rect) {
        let strength = self.strength * painter.opacity();
        if !strength.is_finite() || strength <= 0.0 || !painter.is_visible() {
            return;
        }
        let height = container.height();
        let live = glass::renderer_available(painter.ctx());
        for (band, top) in [
            (self.top_band(container, height), true),
            (self.bottom_band(container, height), false),
        ] {
            let Some(band) = band else { continue };
            let softness = self.softness.min(band.height()).max(0.0);
            if live {
                self.paint_live(painter, band, top, strength, softness, clip);
            } else {
                self.paint_fallback(painter, band, top, strength, softness);
            }
        }
    }

    fn top_band(&self, container: Rect, height: f32) -> Option<Rect> {
        let h = self.top.min(height);
        (h > 0.0).then(|| {
            Rect::from_min_max(
                pos2(container.left(), container.top()),
                pos2(container.right(), container.top() + h),
            )
        })
    }

    fn bottom_band(&self, container: Rect, height: f32) -> Option<Rect> {
        let h = self.bottom.min(height);
        (h > 0.0).then(|| {
            Rect::from_min_max(
                pos2(container.left(), container.bottom() - h),
                pos2(container.right(), container.bottom()),
            )
        })
    }

    /// The background glass material: fully transparent, no refraction, no
    /// rim, and the strongest blur the existing tuning supports.
    fn material() -> Glass {
        Glass::new(0.0)
            .mode(GlassMode::Frost)
            .with_tuning(GlassTuning {
                blur: 2.0,
                refraction: 0.0,
                rim: 0.0,
            })
    }

    fn paint_live(
        &self,
        painter: &Painter,
        band: Rect,
        top: bool,
        strength: f32,
        softness: f32,
        clip: Rect,
    ) {
        let material = Self::material();
        for strip in strips(band, top, softness) {
            let rect = strip.rect.intersect(clip);
            if !rect.is_positive() {
                continue;
            }
            let opacity = (strength * strip.opacity).clamp(0.0, 1.0);
            if opacity <= 0.001 {
                continue;
            }
            let Some(region) =
                material.region(rect, CornerRadiusF32::ZERO, opacity, GlassProfile::Dock)
            else {
                continue;
            };
            let shape = glass::backdrop_shape(painter.ctx(), region);
            if !matches!(shape, Shape::Noop) {
                painter.add(shape);
            }
        }
    }

    fn paint_fallback(
        &self,
        painter: &Painter,
        band: Rect,
        top: bool,
        strength: f32,
        softness: f32,
    ) {
        let edge = (strength * self.scrim).clamp(0.0, 1.0);
        if edge <= 0.0 {
            return;
        }
        let height = band.height();
        let solid = (height - softness).max(0.0);
        let mut rows: Vec<(f32, f32)> = Vec::with_capacity(FALLBACK_STEPS + 2);
        rows.push((0.0, 1.0));
        if solid > 0.0 {
            rows.push((solid, 1.0));
        }
        if softness > 0.0 {
            for step in 1..=FALLBACK_STEPS {
                let depth = solid + softness * step as f32 / FALLBACK_STEPS as f32;
                let alpha = (1.0 - step as f32 / FALLBACK_STEPS as f32).max(0.0);
                rows.push((depth, alpha));
            }
        }
        let mut rows: Vec<(f32, f32)> = rows
            .into_iter()
            .map(|(depth, alpha)| {
                let y = if top {
                    band.top() + depth
                } else {
                    band.bottom() - depth
                };
                (y, alpha)
            })
            .collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        if rows.len() < 2 {
            return;
        }
        let background = self.theme.background;
        let mut mesh = egui::Mesh::default();
        for &(y, alpha) in &rows {
            let color = background.gamma_multiply((edge * alpha).clamp(0.0, 1.0));
            mesh.colored_vertex(pos2(band.left(), y), color);
            mesh.colored_vertex(pos2(band.right(), y), color);
        }
        for row in 0..rows.len() - 1 {
            let upper = (row * 2) as u32;
            let lower = upper + 2;
            mesh.add_triangle(upper, lower, upper + 1);
            mesh.add_triangle(upper + 1, lower, lower + 1);
        }
        painter.add(Shape::mesh(mesh));
    }
}

/// One horizontal slice of a band and the fraction of the total strength it
/// carries. A band is either one solid slice (hard edge), or a solid slice
/// plus up to [`SOFT_STEPS`] feathered slices whose strength decreases towards
/// the inner edge.
struct Strip {
    rect: Rect,
    opacity: f32,
}

/// Number of feather strips for a given softness. Each strip has to be at
/// least [`MIN_FEATHER_STRIP`] points tall, otherwise the glass region is
/// rejected. A feather narrower than one strip becomes a hard edge on the
/// live path.
fn feather_steps(softness: f32) -> usize {
    if softness < MIN_FEATHER_STRIP {
        return 0;
    }
    ((softness / MIN_FEATHER_STRIP).floor() as usize).clamp(1, SOFT_STEPS)
}

fn strips(band: Rect, top: bool, softness: f32) -> Vec<Strip> {
    let height = band.height();
    let softness = softness.clamp(0.0, height);
    let steps = feather_steps(softness);
    let softness = if steps == 0 { 0.0 } else { softness };
    let solid = height - softness;
    let mut strips = Vec::with_capacity(SOFT_STEPS + 1);
    if solid > 0.0 {
        let rect = if top {
            Rect::from_min_max(
                pos2(band.left(), band.top()),
                pos2(band.right(), band.top() + solid),
            )
        } else {
            Rect::from_min_max(
                pos2(band.left(), band.bottom() - solid),
                pos2(band.right(), band.bottom()),
            )
        };
        strips.push(Strip { rect, opacity: 1.0 });
    }
    if softness > 0.0 {
        for step in 0..steps {
            let near = solid + softness * step as f32 / steps as f32;
            let far = solid + softness * (step + 1) as f32 / steps as f32;
            let (y0, y1) = if top {
                (band.top() + near, band.top() + far)
            } else {
                (band.bottom() - far, band.bottom() - near)
            };
            // Evaluate the ramp at the slice centre so the sampled strength
            // approximates the continuous falloff on both sides of the band.
            let opacity = 1.0 - (step as f32 + 0.5) / steps as f32;
            strips.push(Strip {
                rect: Rect::from_min_max(pos2(band.left(), y0), pos2(band.right(), y1)),
                opacity: opacity.clamp(0.0, 1.0),
            });
        }
    }
    strips
}

fn sanitize_extent(value: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}
