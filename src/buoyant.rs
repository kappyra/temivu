//! Floating glass and elevated surfaces with optional spring lift.
#![doc = include_str!("../docs/BUOYANT.md")]

use crate::{
    EffectSurface, Glass, GlassProfile, Theme, Vesper,
    motion::{scale_around, spring_bool},
};
use egui::{
    Color32, Frame, Id, InnerResponse, Margin, Rect, Stroke, Ui, emath::TSTransform,
    epaint::Shadow, vec2,
};

const DEFAULT_RADIUS: f32 = 22.0;
const DEFAULT_PADDING: i8 = 12;
const DEFAULT_LIFT: f32 = 2.0;
const PILL_RADIUS: f32 = 255.0;

/// Where the surface material comes from when the caller did not choose one.
#[derive(Clone, Copy)]
enum GlassSource {
    /// Follow `Glass::context`; a solid surface when no context material exists.
    Ambient,
    /// Use exactly this material (`None` forces the solid surface).
    Explicit(Option<Glass>),
}

/// Where the interaction light comes from when the caller did not choose one.
#[derive(Clone, Copy)]
enum LightingSource {
    /// Follow `Vesper::context`, falling back to `Vesper::subtle()` on glass.
    Ambient,
    /// Use exactly this light (`None` turns lighting off).
    Explicit(Option<Vesper>),
}

/// Corner treatment of the surface.
#[derive(Clone, Copy)]
enum Radius {
    Points(f32),
    Pill,
}

/// A floating glass or elevated surface for arbitrary egui content.
///
/// `Buoyant` frames any `FnOnce(&mut Ui) -> R` content in a rounded, shadowed
/// surface, optionally backed by Temivu's live glass and Vesper lighting. A
/// subtle spring raises the surface and deepens its shadow while the pointer
/// hovers or presses inside it. The lift is a paint-only transform: layout,
/// child hit areas, focus and clicks are untouched.
///
/// The surface is an inline container. To float above other content, place it
/// in an `egui::Area` (or another overlay) and give every surface a stable
/// [`Id`] unique within its parent.
///
/// ```
/// use egui::Id;
/// use temivu::{Buoyant, Glass, Theme};
///
/// fn floating_search(ui: &mut egui::Ui, theme: &Theme) {
///     Buoyant::new(Id::unique("floating-search"), theme)
///         .glass(Some(Glass::soft_prism()))
///         .pill()
///         .padding(egui::Margin::symmetric(18, 10))
///         .show(ui, |ui| {
///             ui.label("Search");
///         });
/// }
/// ```
pub struct Buoyant<'a> {
    id: Id,
    theme: &'a Theme,
    glass: GlassSource,
    glass_profile: GlassProfile,
    lighting: LightingSource,
    radius: Radius,
    padding: Margin,
    shadow: Option<Shadow>,
    lift: f32,
}

impl<'a> Buoyant<'a> {
    /// Start a floating surface with a stable identity and the theme it follows.
    ///
    /// The identity keys the hover/press springs and the remembered bounds used
    /// to observe the pointer, so it must stay the same on every frame and stay
    /// unique among surfaces in the same parent.
    ///
    /// Without further configuration the surface follows `Glass::context`
    /// (falling back to a solid elevated card), inherits `Vesper::context`, and
    /// uses a 22 pt corner radius, 12 pt padding, a soft theme shadow and a
    /// 2 pt hover/press lift.
    pub fn new(id: Id, theme: &'a Theme) -> Self {
        Self {
            id,
            theme,
            glass: GlassSource::Ambient,
            glass_profile: GlassProfile::Floating,
            lighting: LightingSource::Ambient,
            radius: Radius::Points(DEFAULT_RADIUS),
            padding: Margin::same(DEFAULT_PADDING),
            shadow: Some(default_shadow(theme)),
            lift: DEFAULT_LIFT,
        }
    }

    /// Choose the glass material for this surface.
    ///
    /// `Some(material)` uses that material even when no context glass is set.
    /// `None` forces the solid elevated fallback (with a renderer installed,
    /// no glass callback is issued). Leaving this unset follows
    /// `Glass::context(ctx)`; when no context material exists the surface is a
    /// solid card. A live [`crate::GlassRenderer`] is required to blur the
    /// backdrop; without one, the glass material falls back to its tinted fill.
    pub fn glass(mut self, glass: Option<Glass>) -> Self {
        self.glass = GlassSource::Explicit(glass);
        self
    }

    /// Select the backdrop treatment sent to the glass renderer.
    ///
    /// The default [`GlassProfile::Floating`] blurs evenly; [`GlassProfile::Dock`]
    /// widens the diffusion for a surface sitting at a scroll edge.
    pub fn glass_profile(mut self, profile: GlassProfile) -> Self {
        self.glass_profile = profile;
        self
    }

    /// Choose the interaction light for this surface.
    ///
    /// `Some(style)` uses that light, `None` turns lighting off. Leaving this
    /// unset inherits `Vesper::context(ctx)`; when the context has no light and
    /// the surface is glass, [`Vesper::subtle`] is used.
    pub fn lighting(mut self, lighting: Option<Vesper>) -> Self {
        self.lighting = LightingSource::Explicit(lighting);
        self
    }

    /// Set the corner radius in logical points (bounded to `0..=255`).
    ///
    /// Non-finite positive radii behave like [`Self::pill`]; a negative radius
    /// produces square corners. A `NaN` radius restores the default 22 pt.
    pub fn radius(mut self, radius: f32) -> Self {
        let radius = if radius.is_nan() {
            DEFAULT_RADIUS
        } else {
            radius.max(0.0)
        };
        self.radius = Radius::Points(radius);
        self
    }

    /// Use fully rounded, capsule-like ends for narrow surfaces.
    ///
    /// The effective radius is clamped to half of the surface's shorter side,
    /// so a tall card keeps a rounded-rectangle silhouette instead of a lens.
    pub fn pill(mut self) -> Self {
        self.radius = Radius::Pill;
        self
    }

    /// Set the inset between the surface edge and its content.
    pub fn padding(mut self, padding: impl Into<Margin>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Override the resting shadow; pass `None` to remove it entirely.
    ///
    /// The shadow deepens with the hover/press lift. The default is a soft
    /// black shadow sized for the active theme. Glass tints and scales the
    /// configured shadow with its material.
    pub fn shadow(mut self, shadow: impl Into<Option<Shadow>>) -> Self {
        self.shadow = shadow.into();
        self
    }

    /// Set the upward travel in logical points at full hover (default `2.0`).
    ///
    /// `0.0` disables the lift. Values are bounded to `0..=12`. The press
    /// spring adds a little more travel and a slight scale-down, and the shadow
    /// deepens with either phase. Reduced motion, the theme's animation master
    /// switch and a zero egui animation time disable the lift completely, so
    /// the surface stays at its resting elevation.
    pub fn lift(mut self, lift: f32) -> Self {
        self.lift = if lift.is_finite() {
            lift.clamp(0.0, 12.0)
        } else {
            0.0
        };
        self
    }

    /// Draw the surface around `content` and return the content's result.
    ///
    /// The returned [`InnerResponse::response`] is the surface's hover-only
    /// response (it reports hover, not clicks). Interactive children keep their
    /// own responses; the surface never claims clicks, drags or focus. The
    /// inner value is exactly what `content` returned.
    ///
    /// Call this on every frame while the surface is visible. Hover and press
    /// are observed from the previous frame's bounds, so a surface that appears
    /// under an already-resting pointer settles into its lift on the next frame.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let ctx = ui.ctx().clone();
        let theme = self.theme;

        let glass = match self.glass {
            GlassSource::Ambient => Glass::context(&ctx),
            GlassSource::Explicit(glass) => glass,
        };
        let lighting = match self.lighting {
            LightingSource::Ambient => {
                Vesper::context(&ctx).or_else(|| glass.is_some().then(Vesper::subtle))
            }
            LightingSource::Explicit(lighting) => lighting,
        };

        // Hover and press must be known before painting so the shadow can be
        // deepened in the same frame as the transform. The surface therefore
        // observes the bounds it painted last frame, the same pattern the
        // custom controls use for their accumulated hover state.
        let previous = ctx.data(|data| data.get_temp::<Rect>(self.id.with("buoyant-bounds")));
        let interactive = ui.is_enabled() && ui.is_visible() && ui.clip_rect().is_positive();
        let hovered = interactive && previous.is_some_and(|rect| ui.rect_contains_pointer(rect));
        let held = hovered
            && ui.input(|input| {
                input.pointer.primary_down()
                    && input
                        .pointer
                        .press_origin()
                        .is_some_and(|origin| previous.is_some_and(|rect| rect.contains(origin)))
            });

        let lift_allowed = self.lift > 0.0 && theme.motion.animations_enabled(&ctx);
        // Keep the tracks current even while the lift is disabled, so turning
        // reduced motion back off never resumes a stale hover or press.
        let hover_spring = spring_bool(&ctx, self.id.with("buoyant-hover"), hovered, theme);
        let press_spring = spring_bool(&ctx, self.id.with("buoyant-press"), held, theme);
        let (hover, press) = if lift_allowed {
            (hover_spring.clamp(0.0, 1.25), press_spring.clamp(0.0, 1.25))
        } else {
            (0.0, 0.0)
        };

        let shadow_phase = (hover * 0.85 + press * 0.45).clamp(0.0, 1.3);
        let shadow = self
            .shadow
            .map(|shadow| deepen_shadow(shadow, shadow_phase));
        let radius = match self.radius {
            Radius::Points(points) => points.clamp(0.0, PILL_RADIUS),
            Radius::Pill => PILL_RADIUS,
        };
        let frame = Frame::new()
            .fill(theme.card)
            .stroke(Stroke::new(1.0, theme.border))
            .corner_radius(radius)
            .inner_margin(self.padding)
            .shadow(shadow.unwrap_or_default());

        let travel = self.lift * (hover * 0.72 + press * 0.52).clamp(0.0, 1.3);
        let scale = 1.0 + 0.012 * hover - 0.018 * press;
        let transform = if travel <= 0.0001 && (scale - 1.0).abs() <= 0.0001 {
            TSTransform::IDENTITY
        } else if let Some(rect) = previous {
            let pivot = rect.center();
            TSTransform::from_translation(vec2(0.0, -travel)) * scale_around(pivot, scale)
        } else {
            TSTransform::IDENTITY
        };

        let surface = EffectSurface::new(theme)
            .frame(frame)
            .glass(glass)
            .glass_profile(self.glass_profile)
            .lighting(lighting)
            .id_salt(self.id);
        // A visual transform keeps child layout, focus and hit areas at their
        // resting position. The wrapper is always present so widget IDs stay
        // stable when the surface starts or stops lifting.
        let result = ui
            .with_visual_transform(transform, |ui| surface.show(ui, content))
            .inner;
        let bounds = result.response.rect;
        ctx.data_mut(|data| data.insert_temp(self.id.with("buoyant-bounds"), bounds));
        result
    }
}

fn default_shadow(theme: &Theme) -> Shadow {
    Shadow {
        offset: [0, 8],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(if theme.dark { 96 } else { 34 }),
    }
}

/// Grow a shadow's blur, downward offset and opacity as the surface lifts.
fn deepen_shadow(base: Shadow, amount: f32) -> Shadow {
    if amount <= 0.001 || base.color.a() == 0 {
        return base;
    }
    let amount = amount.clamp(0.0, 1.5);
    let [r, g, b, alpha] = base.color.to_srgba_unmultiplied();
    let alpha = (f32::from(alpha) * (1.0 + 0.42 * amount))
        .min(255.0)
        .round() as u8;
    let blur = (f32::from(base.blur) + 8.0 * amount).min(255.0).round() as u8;
    let offset_y = (f32::from(base.offset[1]) + 4.0 * amount).round() as i8;
    Shadow {
        offset: [base.offset[0], offset_y],
        blur,
        spread: base.spread,
        color: Color32::from_rgba_unmultiplied(r, g, b, alpha),
    }
}
