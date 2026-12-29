//! Optional optical material for floating surfaces and app-owned backdrops.
use crate::{LightSurface, Theme, Vesper};
use egui::{
    Color32, Context, Frame, Id, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, TextureId, Vec2,
    epaint::{CornerRadiusF32, Mesh, Vertex, WHITE_UV},
};
use std::sync::Arc;

/// Appearance of floating glass. Tint ranges from clear to opaque.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glass {
    tint: f32,
    mode: GlassMode,
    tuning: GlassTuning,
}

/// Optical treatment of the live backdrop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlassMode {
    /// Even backdrop diffusion with a translucent matte tint.
    Frost,
    /// A softer, lightly tinted lens with a satin finish.
    SoftPrism,
    /// Optical glass with a clearer core and a refracting bevel.
    #[default]
    Prism,
    /// Adaptive frosted glass. The live renderer heavily blurs and desaturates
    /// the backdrop, then fills the surface with milky color: light scenes
    /// lift to a cool pearl, dark scenes deepen to a translucent navy, and
    /// colored scenes keep their ambient hue under a pearl/navy glaze.
    Opal,
}

/// The type of surface whose background is being sampled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlassProfile {
    #[default]
    Floating,
    /// Wider vertical diffusion for controls along a scroll edge.
    Dock,
}

/// Multipliers for the selected material. Values are bounded to `0.0..=2.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassTuning {
    /// Strength of the live backdrop blur.
    pub blur: f32,
    /// Distance light bends at Prism's bevel.
    pub refraction: f32,
    /// Visibility of the glass edge. Frost uses a fine outline.
    pub rim: f32,
}

impl Default for GlassTuning {
    fn default() -> Self {
        Self {
            blur: 1.0,
            refraction: 1.0,
            rim: 1.0,
        }
    }
}

/// Paint parameters passed to an application's graphics backend.
#[derive(Clone, Copy, Debug)]
pub struct GlassRegion {
    pub rect: Rect,
    pub corners: CornerRadiusF32,
    pub mode: GlassMode,
    pub profile: GlassProfile,
    pub tint: f32,
    pub strength: f32,
    pub tuning: GlassTuning,
}

impl GlassRegion {
    /// Update the lens to the final viewport in `egui::PaintCallbackInfo`.
    /// egui can translate or scale the callback after the widget has laid it out.
    pub fn with_paint_bounds(mut self, rect: Rect) -> Self {
        if self.rect.width() > 0.0 {
            self.corners *= rect.width() / self.rect.width();
        }
        self.rect = rect;
        self
    }
}

/// A renderer adapter that samples content already painted beneath a surface.
pub trait GlassRenderer: Send + Sync {
    /// Whether live sampling is available on the current device.
    fn available(&self) -> bool {
        true
    }

    fn callback(&self, region: GlassRegion) -> egui::PaintCallback;
}

/// An app-owned, softly filtered texture in the same coordinates as the surface.
/// Paint the source artwork behind the surface at these bounds.
#[derive(Clone, Copy, Debug)]
pub struct GlassBackdrop {
    pub texture: TextureId,
    pub bounds: Rect,
}

impl Default for Glass {
    fn default() -> Self {
        Self {
            tint: 0.4,
            mode: GlassMode::Prism,
            tuning: GlassTuning::default(),
        }
    }
}

impl Glass {
    /// Use a tint between zero and one. Out-of-range values are clamped.
    pub fn new(tint: f32) -> Self {
        Self::default().with_tint(tint)
    }

    /// Diffuse backdrop glass with a matte surface.
    pub fn frost() -> Self {
        Self::new(0.24).mode(GlassMode::Frost)
    }

    /// Lighter frost with a color-preserving backdrop and no optical bevel.
    ///
    /// Uses the same diffuse treatment as [`GlassMode::Frost`] with a lighter
    /// tint, shallower blur, and subtler edge. Live renderers receive those
    /// settings through the standard [`GlassRegion`].
    pub fn clear_frost() -> Self {
        Self::new(0.06)
            .mode(GlassMode::Frost)
            .with_tuning(GlassTuning {
                blur: 0.52,
                rim: 0.72,
                ..GlassTuning::default()
            })
    }

    /// Clear optical glass with a polished, refracting rim.
    pub fn prism() -> Self {
        Self::new(0.22)
    }

    /// Optical glass with more diffusion and a softer, milkier finish.
    pub fn soft_prism() -> Self {
        Self::new(0.28).mode(GlassMode::SoftPrism)
    }

    /// Adaptive frosted glass: a milky pearl surface over light content, deep
    /// translucent navy over dark content, and a softly tinted frosted glaze
    /// over colored content. Without a live renderer it falls back to a static
    /// cool-pearl surface on a light theme and deep navy on a dark theme.
    pub fn opal() -> Self {
        Self::new(0.2).mode(GlassMode::Opal)
    }

    /// Set the tint between zero and one while retaining the current material.
    pub fn with_tint(mut self, tint: f32) -> Self {
        if tint.is_finite() {
            self.tint = tint.clamp(0.0, 1.0);
        }
        self
    }

    /// Adjust blur, refraction and rim independently.
    pub fn with_tuning(mut self, tuning: GlassTuning) -> Self {
        let multiplier = |value: f32| {
            if value.is_finite() {
                value.clamp(0.0, 2.0)
            } else {
                1.0
            }
        };
        self.tuning = GlassTuning {
            blur: multiplier(tuning.blur),
            refraction: multiplier(tuning.refraction),
            rim: multiplier(tuning.rim),
        };
        self
    }

    pub fn tuning(self) -> GlassTuning {
        self.tuning
    }

    /// Return the configured tint strength.
    pub fn tint(self) -> f32 {
        self.tint
    }

    pub fn mode(mut self, mode: GlassMode) -> Self {
        self.mode = mode;
        self
    }

    /// Install or remove a graphics backend for live blur and refraction.
    /// Install once per context. The backend owns its graphics resources.
    pub fn set_renderer(ctx: &Context, renderer: Option<Arc<dyn GlassRenderer>>) {
        let id = Id::unique("temivu-glass-renderer");
        ctx.data_mut(|data| {
            if let Some(renderer) = renderer {
                data.insert_temp(id, renderer);
            } else {
                data.remove::<Arc<dyn GlassRenderer>>(id);
            }
        });
        ctx.request_repaint();
    }

    fn renderer(ctx: &Context) -> Option<Arc<dyn GlassRenderer>> {
        ctx.data(|data| {
            data.get_temp::<Arc<dyn GlassRenderer>>(Id::unique("temivu-glass-renderer"))
        })
        .filter(|renderer| renderer.available())
    }

    /// Enable glass on floating Temivu surfaces in this context.
    /// Pass `None` to restore opaque surfaces.
    pub fn set_context(ctx: &Context, glass: Option<Self>) {
        if Self::context(ctx) == glass {
            return;
        }
        ctx.data_mut(|data| {
            let id = Id::unique("temivu-glass-material");
            if let Some(glass) = glass {
                data.insert_temp(id, glass);
            } else {
                data.remove::<Self>(id);
            }
        });
        ctx.request_repaint();
    }

    pub fn context(ctx: &Context) -> Option<Self> {
        ctx.data(|data| data.get_temp(Id::unique("temivu-glass-material")))
    }

    /// Wrap arbitrary content in a glass frame. Use an egui `Area` or overlay
    /// to float the frame above other content. The caller owns placement,
    /// spacing, shape, and interaction. Choose a material per surface. Nest
    /// calls to place a lens inside a frosted surface. The inner glass samples
    /// the outer material with a live renderer installed.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        theme: &Theme,
        frame: Frame,
        profile: GlassProfile,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let live = (ui.is_visible() && self.tint < 0.999)
            .then(|| Self::renderer(ui.ctx()))
            .flatten();
        let frame = self.tinted_frame(theme, frame, live.is_some());
        if let Some(renderer) = live {
            return self.show_live_frame(ui, theme, frame, profile, 1.0, renderer.as_ref(), add);
        }
        frame.show(ui, add)
    }

    #[allow(clippy::too_many_arguments)] // material, profile and fade share one paint slot
    fn show_live_frame<R>(
        self,
        ui: &mut egui::Ui,
        theme: &Theme,
        frame: Frame,
        profile: GlassProfile,
        strength: f32,
        renderer: &dyn GlassRenderer,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let slot = ui.painter().add(Shape::Noop);
        // Keep the backdrop callback a direct shape so renderers and callers
        // can still find it; dark themes add the optical rim in its own slot
        // just above it.
        let rim_slot = theme.dark.then(|| ui.painter().add(Shape::Noop));
        let response = frame.show(ui, add);
        let rect = response.response.rect - frame.outer_margin;
        let strength = (strength * ui.painter().opacity()).clamp(0.0, 1.0);
        if strength > 0.001 && ui.is_rect_visible(rect) {
            // On dark surfaces the live lens gets the same fine sheen and
            // all-around hairline as the fallback, so its boundary reads on
            // black. Light surfaces keep their original optical rim only.
            if let Some(rim_slot) = rim_slot {
                ui.painter().set(
                    rim_slot,
                    self.rim(theme, rect, frame.corner_radius.into(), 0.8 * strength),
                );
            }
            ui.painter().set(
                slot,
                self.live_shape(
                    renderer,
                    rect,
                    frame.corner_radius.into(),
                    strength,
                    profile,
                ),
            );
        }
        response
    }

    /// Paint a glass surface at its outer bounds. Without a supplied texture,
    /// regular alpha blending shows the underlying UI through the material.
    pub fn paint(
        self,
        painter: &Painter,
        theme: &Theme,
        rect: Rect,
        frame: Frame,
        backdrop: Option<GlassBackdrop>,
    ) {
        self.paint_into(painter, theme, rect, frame, backdrop, |shape| {
            painter.add(shape);
        });
    }

    /// Build the glass background for a reserved paint slot under widget content.
    pub fn shape(
        self,
        painter: &Painter,
        theme: &Theme,
        rect: Rect,
        frame: Frame,
        backdrop: Option<GlassBackdrop>,
    ) -> Shape {
        let mut parts = Vec::with_capacity(4);
        self.paint_into(painter, theme, rect, frame, backdrop, |shape| {
            parts.push(shape)
        });
        Shape::Vec(parts)
    }

    fn paint_into(
        self,
        painter: &Painter,
        theme: &Theme,
        rect: Rect,
        frame: Frame,
        backdrop: Option<GlassBackdrop>,
        mut add: impl FnMut(Shape),
    ) {
        if !rect.is_finite() || !rect.is_positive() || !painter.is_visible() {
            return;
        }
        let has_backdrop =
            backdrop.is_some_and(|b| b.bounds.is_finite() && b.bounds.contains_rect(rect));
        let live = Self::renderer(painter.ctx());
        let frame = self.tinted_frame(theme, frame, has_backdrop || live.is_some());
        let corners = frame.corner_radius.into();
        if let Some(renderer) = &live {
            add(self.live_shape(
                renderer.as_ref(),
                rect,
                corners,
                painter.opacity(),
                GlassProfile::Floating,
            ));
        }
        if frame.shadow.color != Color32::TRANSPARENT {
            add(frame.shadow.as_shape(rect, frame.corner_radius).into());
        }
        if let Some(backdrop) =
            backdrop.filter(|_| live.is_none() && has_backdrop && frame.fill.a() < 255)
        {
            let mut mesh = Mesh::with_texture(backdrop.texture);
            let band = (rect.size().min_elem() * 0.36).min(21.0);
            let lens = match self.mode {
                GlassMode::Frost => 0.0,
                GlassMode::SoftPrism => 0.38,
                GlassMode::Prism => 0.65,
                GlassMode::Opal => 0.48,
            };
            let bend = band * (1.0 - 0.35 * self.tint) * lens * self.tuning.refraction;
            let feather = (band * 0.25).min(1.0);
            for (inset, offset, alpha) in [
                (0.0, bend, 0),
                (feather, bend, 255),
                (band * 0.52, bend * 0.47, 255),
                (band, 0.0, 255),
            ] {
                for (position, normal) in outline(rect, corners, inset) {
                    let sample = position + normal * offset;
                    let uv = (sample - backdrop.bounds.min) / backdrop.bounds.size();
                    mesh.vertices.push(Vertex {
                        pos: position,
                        uv: Pos2::new(uv.x.clamp(0.0, 1.0), uv.y.clamp(0.0, 1.0)),
                        color: Color32::from_white_alpha(alpha),
                    });
                }
            }
            let core = 3 * RING;
            for ring in 0..3 {
                connect_rings(&mut mesh, ring * RING);
            }
            for i in 1..RING - 1 {
                mesh.add_triangle(core, core + i, core + i + 1);
            }
            add(Shape::mesh(mesh));
        }
        add(egui::epaint::RectShape::new(
            rect,
            frame.corner_radius,
            frame.fill,
            frame.stroke,
            StrokeKind::Inside,
        )
        .into());
        if live.is_none() || theme.dark {
            add(self.rim(theme, rect, corners, 0.8));
        }
    }

    fn live_shape(
        self,
        renderer: &dyn GlassRenderer,
        rect: Rect,
        corners: CornerRadiusF32,
        strength: f32,
        profile: GlassProfile,
    ) -> Shape {
        self.region(rect, corners, strength, profile)
            .map_or(Shape::Noop, |region| {
                Shape::Callback(renderer.callback(region))
            })
    }

    pub(crate) fn region(
        self,
        rect: Rect,
        corners: CornerRadiusF32,
        strength: f32,
        profile: GlassProfile,
    ) -> Option<GlassRegion> {
        if !rect.is_finite()
            || rect.size().min_elem() < 4.0
            || strength <= 0.001
            || self.tint >= 0.999
        {
            return None;
        }
        Some(GlassRegion {
            rect,
            corners,
            mode: self.mode,
            profile,
            tint: self.tint,
            strength: strength.clamp(0.0, 1.0),
            tuning: self.tuning,
        })
    }

    fn tinted_frame(self, theme: &Theme, mut frame: Frame, has_backdrop: bool) -> Frame {
        let [r, g, b, alpha] = frame.fill.to_srgba_unmultiplied();
        let minimum = match (self.mode, has_backdrop) {
            (GlassMode::Frost, true) => 0.16,
            (GlassMode::SoftPrism, true) => 0.28,
            (GlassMode::Prism, true) => 0.20,
            // Opal's frosted fill is a subtle theme glaze; the live shader
            // supplies the adaptive milky color that follows the backdrop.
            (GlassMode::Opal, true) => 0.06,
            (GlassMode::Frost | GlassMode::SoftPrism, false) => 0.91,
            (GlassMode::Prism, false) => 0.85,
            (GlassMode::Opal, false) => 0.86,
        };
        let opacity = if self.mode == GlassMode::Opal && has_backdrop {
            // Keep the live glaze faint at low tint so dark content stays
            // dark even in a light theme; raising the tint slider builds the
            // fill toward a denser surface instead of a fixed pearl veil.
            let t = self.tint;
            let eased = t * t * (3.0 - 2.0 * t);
            minimum + (0.78 - minimum) * eased
        } else {
            egui::lerp(minimum..=1.0, self.tint)
        };
        let [r, g, b] = if self.mode == GlassMode::Opal {
            // Blend the base material strongly toward the opal ambient: cool
            // pearl on light themes, deep navy on dark themes. The live shader
            // adds the frosted backdrop color underneath; the frame fill only
            // adds a faint pearl/navy glaze on top.
            let palette = if theme.dark {
                [16.0, 30.0, 62.0]
            } else {
                [238.0, 243.0, 249.0]
            };
            let blend = if has_backdrop { 0.85 } else { 0.70 };
            [
                egui::lerp(r as f32..=palette[0], blend).round() as u8,
                egui::lerp(g as f32..=palette[1], blend).round() as u8,
                egui::lerp(b as f32..=palette[2], blend).round() as u8,
            ]
        } else {
            [r, g, b]
        };
        frame.fill =
            Color32::from_rgba_unmultiplied(r, g, b, (f32::from(alpha) * opacity).round() as u8);
        if frame.stroke.width > 0.0 {
            let [light, dark] = match (self.mode, has_backdrop) {
                (GlassMode::Frost, _) => [12, 48],
                // The lens already draws a directional rim. Keep the frame
                // stroke quiet so the two edges do not add up to a hard line.
                // Dark themes lift the white edge so it stays readable on
                // black; light themes keep their original quieter values.
                (GlassMode::SoftPrism, true) => [7, 40],
                (GlassMode::SoftPrism, false) => [12, 42],
                (GlassMode::Prism, true) => [7, 40],
                (GlassMode::Prism, false) => [15, 46],
                (GlassMode::Opal, true) => [9, 42],
                (GlassMode::Opal, false) => [13, 46],
            };
            let edge = if theme.dark {
                Color32::from_white_alpha(dark)
            } else {
                Color32::from_black_alpha(light)
            };
            frame.stroke = Stroke::new(frame.stroke.width, edge.gamma_multiply(self.tuning.rim));
        }
        let shadow = match self.mode {
            GlassMode::Frost => 0.55,
            GlassMode::SoftPrism | GlassMode::Prism => 0.65,
            GlassMode::Opal => 0.62,
        };
        frame.shadow.color = frame.shadow.color.gamma_multiply(shadow);
        frame
    }

    pub(crate) fn rim(
        self,
        theme: &Theme,
        rect: Rect,
        corners: CornerRadiusF32,
        polish: f32,
    ) -> Shape {
        if !rect.is_finite()
            || !rect.is_positive()
            || self.mode == GlassMode::Frost
            || self.tuning.rim == 0.0
        {
            return Shape::Noop;
        }
        let outer = 0.7_f32.min(rect.size().min_elem() * 0.15);
        let inner = (outer + 1.6).min(rect.size().min_elem() * 0.4);
        let mut mesh = Mesh::default();
        let polish = polish
            * if self.mode == GlassMode::SoftPrism {
                0.60
            } else {
                1.0
            };
        // Dark surfaces need a brighter sheen to read against black. Light
        // surfaces keep their original sheen strength.
        let strength = if theme.dark { 150.0 } else { 96.0 } * self.tuning.rim;
        for (inset, weight) in [(outer, 1.0), (inner, 0.0)] {
            for (position, normal) in outline(rect, corners, inset) {
                let sheen = (-normal.y * 0.82 - normal.x * 0.45).max(0.0);
                let alpha =
                    (sheen * weight * strength * polish * (1.0 - self.tint * 0.55)).round() as u8;
                mesh.vertices.push(Vertex {
                    pos: position,
                    uv: WHITE_UV,
                    color: Color32::from_white_alpha(alpha),
                });
            }
        }
        connect_rings(&mut mesh, 0);
        let sheen = Shape::mesh(mesh);
        if !theme.dark {
            return sheen;
        }
        // A fine, all-around hairline keeps the silhouette readable on black
        // where the directional sheen falls off to zero (bottom and right).
        let hairline = 0.5_f32.min(rect.size().min_elem() * 0.12);
        let hairline_inner = (hairline + 1.0).min(rect.size().min_elem() * 0.35);
        let hair_alpha = 40.0 * polish * (1.0 - self.tint * 0.4);
        let mut edge = Mesh::default();
        for (inset, weight) in [(hairline, 1.0), (hairline_inner, 0.0)] {
            for (position, _) in outline(rect, corners, inset) {
                let alpha = (hair_alpha * weight).round().clamp(0.0, 255.0) as u8;
                edge.vertices.push(Vertex {
                    pos: position,
                    uv: WHITE_UV,
                    color: Color32::from_white_alpha(alpha),
                });
            }
        }
        connect_rings(&mut edge, 0);
        Shape::Vec(vec![sheen, Shape::mesh(edge)])
    }
}

// A fixed contour grid keeps the lens cost independent of the surface area.
const QUADRANT: [Vec2; 9] = [
    Vec2::new(0.0, -1.0),
    Vec2::new(0.19509, -0.980785),
    Vec2::new(0.382683, -0.92388),
    Vec2::new(0.55557, -0.83147),
    Vec2::new(
        std::f32::consts::FRAC_1_SQRT_2,
        -std::f32::consts::FRAC_1_SQRT_2,
    ),
    Vec2::new(0.83147, -0.55557),
    Vec2::new(0.92388, -0.382683),
    Vec2::new(0.980785, -0.19509),
    Vec2::new(1.0, 0.0),
];
const RING: u32 = 4 * QUADRANT.len() as u32;

fn outline(rect: Rect, radius: CornerRadiusF32, inset: f32) -> impl Iterator<Item = (Pos2, Vec2)> {
    let inner = rect.shrink(inset);
    let max_radius = inner.size().min_elem() * 0.5;
    let rounded = |r: f32| (r - inset).clamp(0.0, max_radius);
    [
        (inner.right_top(), Vec2::new(-1.0, 1.0), rounded(radius.ne)),
        (
            inner.right_bottom(),
            Vec2::new(-1.0, -1.0),
            rounded(radius.se),
        ),
        (
            inner.left_bottom(),
            Vec2::new(1.0, -1.0),
            rounded(radius.sw),
        ),
        (inner.left_top(), Vec2::new(1.0, 1.0), rounded(radius.nw)),
    ]
    .into_iter()
    .enumerate()
    .flat_map(move |(corner, (point, inward, radius))| {
        let center = point + inward * radius;
        QUADRANT.into_iter().map(move |point| {
            let normal = match corner {
                0 => point,
                1 => Vec2::new(-point.y, point.x),
                2 => -point,
                _ => Vec2::new(point.y, -point.x),
            };
            (center + normal * radius, normal)
        })
    })
}

fn connect_rings(mesh: &mut Mesh, start: u32) {
    for i in 0..RING {
        let next = (i + 1) % RING;
        mesh.add_triangle(start + i, start + next, start + RING + i);
        mesh.add_triangle(start + next, start + RING + next, start + RING + i);
    }
}

pub(crate) fn floating_frame(ctx: &Context, theme: &Theme, frame: Frame) -> Frame {
    Glass::context(ctx).map_or(frame, |glass| {
        glass.tinted_frame(theme, frame, Glass::renderer(ctx).is_some())
    })
}

pub(crate) fn live_enabled(ctx: &Context) -> bool {
    Glass::context(ctx).is_some_and(|glass| glass.tint < 0.999) && Glass::renderer(ctx).is_some()
}

pub(crate) fn backdrop_shape(ctx: &Context, region: GlassRegion) -> Shape {
    Glass::renderer(ctx).map_or(Shape::Noop, |renderer| {
        Shape::Callback(renderer.callback(region))
    })
}

pub(crate) fn renderer_available(ctx: &Context) -> bool {
    Glass::renderer(ctx).is_some()
}

pub(crate) fn receive_overlay_light(
    ctx: &Context,
    theme: &Theme,
    layer: egui::LayerId,
    id: Id,
    slot: egui::layers::ShapeIdx,
    rect: Rect,
    frame: Frame,
) {
    if let Some(light) = Vesper::context(ctx) {
        let painter = ctx.layer_painter(layer).with_clip_rect(ctx.content_rect());
        crate::lighting::spill::receive_background_at(
            &painter,
            id.with("glass-light"),
            rect - frame.outer_margin,
            frame.corner_radius.into(),
            &light,
            LightSurface::Glass,
            theme.card,
            slot,
        );
    }
}

/// Fades a live glass material in over an opening or closing transition.
///
/// With a renderer, the material fill, stroke and shadow ramp from transparent
/// to the selected glass material over the whole transition. The filtered
/// backdrop only joins once the surface is mostly formed, so a growing or
/// shrinking popup cannot show a free-floating glass bubble/lens at the
/// trigger. Without a renderer the base material is left intact so content
/// never becomes invisible.
pub(crate) struct GlassTransition {
    enabled: bool,
    live: Option<(Glass, Arc<dyn GlassRenderer>)>,
    mix: f32,
    backdrop_mix: f32,
}

impl GlassTransition {
    pub fn new(ctx: &Context, phase: f32, eligible: bool) -> Self {
        let glass = if eligible { Glass::context(ctx) } else { None };
        let t = phase.clamp(0.0, 1.0);
        let mix = t * t * (3.0 - 2.0 * t);
        // Delay the live backdrop until the surface is nearly at its target
        // size. The fill/stroke still fade from transparent from the first
        // frame, so there is no opaque flash; only the glass lens itself waits.
        let backdrop_t = ((t - 0.60) / 0.40).clamp(0.0, 1.0);
        let backdrop_mix = backdrop_t * backdrop_t * (3.0 - 2.0 * backdrop_t);
        let live = glass
            .filter(|glass| glass.tint < 0.999)
            .and_then(|glass| Glass::renderer(ctx).map(|renderer| (glass, renderer)));
        Self {
            enabled: glass.is_some(),
            live,
            mix,
            backdrop_mix,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn has_backdrop(&self) -> bool {
        self.live.is_some()
    }

    pub fn frame(&self, theme: &Theme, mut frame: Frame) -> Frame {
        if let Some((glass, _)) = &self.live {
            let material = glass.tinted_frame(theme, frame, true);
            // Start fully clear so the first frame shows only the filtered
            // backdrop; tint, stroke and shadow ramp to the material by the
            // end of the transition.
            frame.fill = material.fill.gamma_multiply(self.mix);
            frame.stroke.color = material.stroke.color.gamma_multiply(self.mix);
            frame.shadow.color = material.shadow.color.gamma_multiply(self.mix);
        }
        frame
    }

    pub fn seed_opacity(&self, phase: f32) -> f32 {
        let t = (phase / if self.enabled { 0.055 } else { 0.17 }).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    pub fn with_backdrop(
        &self,
        theme: &Theme,
        shape: Shape,
        rect: Rect,
        corners: CornerRadiusF32,
    ) -> Shape {
        if let Some((glass, renderer)) = &self.live {
            // The backdrop ramps later than the fill, so a small popup/trigger
            // blob never gets a glass lens. Once the surface is mostly formed,
            // the lens fades in with `backdrop_mix` and fades out again before
            // the closing popup shrinks back into its trigger.
            let backdrop = glass.live_shape(
                renderer.as_ref(),
                rect,
                corners,
                self.backdrop_mix,
                GlassProfile::Floating,
            );
            if !matches!(backdrop, Shape::Noop) {
                let mut parts = vec![backdrop, shape];
                if theme.dark {
                    let rim = glass.rim(theme, rect, corners, 0.8 * self.backdrop_mix);
                    if !matches!(rim, Shape::Noop) {
                        parts.push(rim);
                    }
                }
                return Shape::Vec(parts);
            }
        }
        shape
    }

    pub fn region(&self, rect: Rect, corners: CornerRadiusF32) -> Option<GlassRegion> {
        self.live
            .as_ref()
            .and_then(|(glass, _)| glass.region(rect, corners, 1.0, GlassProfile::Floating))
    }

    /// Strength of the filtered backdrop at the current transition phase.
    ///
    /// `0.0` until the surface has mostly formed, then a smooth ramp to `1.0`.
    pub fn backdrop_mix(&self) -> f32 {
        self.backdrop_mix
    }
}

pub(crate) fn show_frame<R>(
    ui: &mut egui::Ui,
    theme: &Theme,
    frame: Frame,
    profile: Option<GlassProfile>,
    glass_strength: f32,
    lighting: Option<Vesper>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let Some(profile) = profile.filter(|_| ui.is_visible()) else {
        return frame.show(ui, add);
    };
    let mut light_slot = None;
    let add = |ui: &mut egui::Ui| {
        if ui.is_enabled() && lighting.is_some_and(|light| light.spill.is_some()) {
            light_slot = Some(ui.painter().add(Shape::Noop));
        }
        add(ui)
    };
    let glass = Glass::context(ui.ctx()).filter(|glass| glass.tint < 0.999);
    let result = match glass.zip(Glass::renderer(ui.ctx())) {
        Some((glass, renderer)) => glass.show_live_frame(
            ui,
            theme,
            frame,
            profile,
            glass_strength,
            renderer.as_ref(),
            add,
        ),
        None => frame.show(ui, add),
    };
    if let (Some(light), Some(slot)) = (lighting, light_slot) {
        crate::lighting::spill::receive_at(
            ui.painter(),
            result.response.id,
            result.response.rect - frame.outer_margin,
            frame.corner_radius.into(),
            &light,
            LightSurface::Glass,
            theme.card,
            slot,
        );
    }
    result
}
