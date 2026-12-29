//! Floating modal sheet with a Tide entrance and header drag dismissal.
//!
//! The compact layout is a share-sheet style bottom sheet: full width, flush
//! to the bottom edge, with large top corners and a large title beside a round
//! floating close button. The desktop layout is a floating responsive panel
//! with the same header.
use crate::{Dialog, Glass, InputMode, LiquidStyle, Theme};
use egui::{Color32, Context, Id, Rect, Response, RichText, Sense, Stroke, Ui, Vec2};

/// A caller-owned modal sheet anchored to the bottom of the window.
///
/// The sheet blocks pointer and keyboard access to the rest of the UI, moves
/// focus into the sheet when it opens and restores the previous focus after a
/// normal dismissal. Escape, the round close button, a downward drag on the
/// header, an enabled backdrop click, and [`Ui::close`] all update `open`.
/// The ID must remain unique and stable while open; call `show` every frame,
/// including while closed, so focus can be restored.
///
/// ```
/// # fn example(ui: &mut egui::Ui, theme: &temivu::Theme, open: &mut bool) {
/// use temivu::Sheet;
/// Sheet::new(egui::Id::unique("filters-sheet"), "Filters", theme).show(
///     ui.ctx(),
///     open,
///     |ui| {
///         ui.label("Sheet content");
///     },
/// );
/// # }
/// ```
///
/// The default transition is [`LiquidStyle::tide`], a bottom-travelling Bloom
/// with a subtle scale. Use [`Sheet::motion`] to choose another preset.
pub struct Sheet<'a> {
    id: Id,
    title: &'a str,
    theme: &'a Theme,
    description: Option<&'a str>,
    dismiss_button: bool,
    barrier_dismissible: bool,
    max_width: Option<f32>,
    input_mode: Option<InputMode>,
    frame: Option<egui::Frame>,
    motion: Option<LiquidStyle>,
}

impl<'a> Sheet<'a> {
    pub fn new(id: Id, title: &'a str, theme: &'a Theme) -> Self {
        Self {
            id,
            title,
            theme,
            description: None,
            dismiss_button: true,
            barrier_dismissible: true,
            max_width: None,
            input_mode: None,
            frame: None,
            motion: None,
        }
    }

    /// Optional supporting text below the title and above the content.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// Show the header's round close button. Defaults to `true`.
    pub fn dismiss_button(mut self, dismiss_button: bool) -> Self {
        self.dismiss_button = dismiss_button;
        self
    }

    /// Whether a backdrop click dismisses the sheet. Defaults to `true`.
    pub fn barrier_dismissible(mut self, dismissible: bool) -> Self {
        self.barrier_dismissible = dismissible;
        self
    }

    /// The maximum total width, including the sheet's padding.
    ///
    /// The compact touch layout is full-width and flush to the bottom edge by
    /// default; setting this builder caps that width explicitly. The desktop
    /// panel defaults to 560 points and is always clamped to the window.
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(max_width);
        self
    }

    /// Select the touch (compact) or desktop layout explicitly.
    pub fn input_mode(mut self, input_mode: InputMode) -> Self {
        self.input_mode = Some(input_mode);
        self
    }

    /// Override the sheet's corners, padding, colors and shadow.
    pub fn frame(mut self, frame: egui::Frame) -> Self {
        self.frame = Some(frame);
        self
    }

    /// Override the entrance and exit motion. Defaults to
    /// [`LiquidStyle::tide`]; the original [`LiquidStyle::bloom`] and other
    /// bottom-travel styles can be used instead. A
    /// [`LiquidStyle::set_context_default`] applies when this is not set.
    pub fn motion(mut self, motion: LiquidStyle) -> Self {
        self.motion = Some(motion);
        self
    }

    /// Returns the content's result while open; updates `open` on dismissal.
    pub fn show<R>(
        self,
        ctx: &Context,
        open: &mut bool,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        let Sheet {
            id,
            title,
            theme,
            description,
            dismiss_button,
            barrier_dismissible,
            max_width,
            input_mode,
            frame,
            motion,
        } = self;
        let viewport = ctx.content_rect();
        let input = input_mode.unwrap_or_else(|| {
            if theme.touch || viewport.width() < 600.0 {
                InputMode::Touch
            } else {
                InputMode::Desktop
            }
        });
        let compact = input == InputMode::Touch;
        let inset = if compact { 0.0 } else { 28.0 };
        let padding = if compact { 20 } else { 28 };
        let target_width = if compact {
            max_width.map_or(viewport.width(), |limit| {
                viewport.width().min(limit.max(0.0))
            })
        } else {
            (viewport.width() - 2.0 * inset)
                .max(0.0)
                .min(max_width.unwrap_or(560.0).max(0.0))
        };
        let width = crate::motion::spring_size(
            ctx,
            id.with("sheet-size"),
            egui::vec2(target_width, 0.0),
            theme,
        )
        .x
        .max(0.0)
        .min(viewport.width());
        let frame = frame.unwrap_or_else(|| {
            // Share-sheet geometry: large top corners only, and no bottom
            // inset on compact so the surface meets the screen edge.
            let radius = if compact {
                egui::CornerRadius {
                    nw: 30,
                    ne: 30,
                    sw: 0,
                    se: 0,
                }
            } else {
                egui::CornerRadius::same(28)
            };
            egui::Frame::new()
                .fill(theme.card)
                .stroke(Stroke::new(1.0, theme.border))
                .corner_radius(radius)
                .inner_margin(egui::Margin {
                    left: padding,
                    right: padding,
                    top: if compact { 16 } else { 24 },
                    bottom: if compact { 18 } else { 24 },
                })
                .shadow(egui::epaint::Shadow {
                    // A compact sheet casts its shadow upward because the
                    // bottom edge sits on the viewport edge.
                    offset: [0, if compact { -6 } else { 8 }],
                    blur: if compact { 28 } else { 32 },
                    spread: 0,
                    color: Color32::from_black_alpha(if theme.dark { 110 } else { 32 }),
                })
        });
        let frame_margin = frame.total_margin();
        let frame_margins = frame_margin.sum();
        let content_width = (width - frame_margins.x).max(0.0);
        let bottom = if compact {
            0.0
        } else {
            inset.min(viewport.height() * 0.06)
        };
        let height_fraction = if compact { 0.82 } else { 0.90 };
        let area = egui::Modal::default_area(id)
            .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -bottom));
        let motion = resolve_motion(motion, ctx);
        Dialog::new(id, title)
            .theme(theme)
            .barrier_dismissible(barrier_dismissible)
            .frame(frame)
            .area(area)
            .slide_from_bottom()
            .liquid(motion)
            .show(ctx, open, |ui| {
                ui.set_width(content_width);
                ui.spacing_mut().item_spacing.y = 0.0;
                let close_size = if compact { 44.0 } else { 40.0 };
                let gap = if compact { 12.0 } else { 16.0 };
                let mut close_rect = None;
                let header = ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    let available = ui.available_width();
                    let text_width = if dismiss_button {
                        (available - close_size - gap).max(0.0)
                    } else {
                        available
                    };
                    ui.vertical(|ui| {
                        ui.set_width(text_width);
                        ui.spacing_mut().item_spacing.y = if compact { 4.0 } else { 6.0 };
                        let heading = ui.label(
                            RichText::new(title)
                                .size(if compact { 27.0 } else { 26.0 })
                                .strong()
                                .color(theme.foreground),
                        );
                        ui.ctx().accesskit_node_builder(heading.id, |node| {
                            node.set_role(egui::accesskit::Role::Heading);
                            node.set_level(2);
                            node.set_label(title);
                        });
                        if let Some(description) = description {
                            ui.label(
                                RichText::new(description)
                                    .size(if compact { 15.0 } else { 14.0 })
                                    .color(theme.muted_foreground),
                            );
                        }
                    });
                    if dismiss_button {
                        let close = close_button(ui, theme, close_size);
                        close_rect = Some(close.rect);
                        if close.clicked() {
                            ui.close();
                        }
                    }
                });
                // Drag-to-dismiss lives on the header and its top/left
                // padding, never on the close button: the hit region stops at
                // the button's left edge.
                let header_rect = header.response.rect;
                let drag_right =
                    close_rect.map_or(header_rect.right(), |rect| rect.left() - gap * 0.5);
                let drag_rect = Rect::from_min_max(
                    egui::pos2(
                        header_rect.left() - frame_margin.left,
                        header_rect.top() - frame_margin.top,
                    ),
                    egui::pos2(drag_right.max(header_rect.left()), header_rect.bottom()),
                );
                let drag = ui
                    .interact(drag_rect, id.with("sheet-header-drag"), Sense::drag())
                    .on_hover_cursor(egui::CursorIcon::Grab);
                let previous = drag_offset(ctx, id);
                let spring = id.with("sheet-grip-return");
                if let Some(delta) = drag.total_drag_delta() {
                    crate::motion::reset(ctx, spring);
                    set_drag_offset(ctx, id, delta.y.clamp(0.0, viewport.height() * 0.75));
                } else if drag.drag_stopped() && previous >= 64.0 {
                    ui.close();
                } else if previous > 0.0 {
                    let offset = crate::motion::spring_f32_with_damping(
                        ctx, spring, previous, 0.0, 0.86, theme,
                    );
                    set_drag_offset(ctx, id, offset.max(0.0));
                }
                let body_gap = if compact { 12.0 } else { 16.0 };
                ui.add_space(body_gap);
                let chrome = frame_margins.y + header_rect.height() + body_gap;
                let max_body = (viewport.height() * height_fraction - chrome).max(0.0);
                egui::ScrollArea::vertical()
                    .id_salt(id.with("sheet-body"))
                    .max_height(max_body)
                    .min_scrolled_height(0.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 10.0;
                        content(ui)
                    })
                    .inner
            })
    }
}

/// A round floating close button with an X icon and the accessible label
/// "Close". It follows the context glass material when one is configured and
/// otherwise uses the theme's secondary surface.
fn close_button(ui: &mut Ui, theme: &Theme, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::accesskit::Role::Button, ui.is_enabled(), "Close")
    });
    let ctx = ui.ctx().clone();
    let hover =
        crate::motion::animate_bool(&ctx, response.id.with("hover"), response.hovered(), theme);
    let held = response.is_pointer_button_down_on()
        || (response.has_focus()
            && ctx.input(|input| {
                input.key_down(egui::Key::Space) || input.key_down(egui::Key::Enter)
            }));
    let press = crate::motion::animate_bool(&ctx, response.id.with("press"), held, theme);
    let radius = (size * 0.5).round() as u8;
    let painter = ui.painter().clone();
    if let Some(glass) = Glass::context(&ctx) {
        let frame = egui::Frame::new()
            .fill(theme.card)
            .stroke(Stroke::new(1.0, theme.border))
            .corner_radius(radius);
        painter.add(glass.shape(&painter, theme, rect, frame, None));
        let tint = (hover * 0.07 + press * 0.08).clamp(0.0, 0.15);
        if tint > 0.001 {
            painter.rect_filled(rect, radius, ink_overlay(theme, tint));
        }
    } else {
        let base = theme.secondary;
        let hovered = theme.hover(base);
        let mut fill = mix_color(base, hovered, hover);
        fill = mix_color(fill, theme.hover(hovered), press);
        painter.rect_filled(rect, radius, fill);
    }
    // Keep a fine hairline in both materials so the round control reads even
    // when a glass fallback blends into a light sheet.
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, theme.border.gamma_multiply(0.85)),
        egui::StrokeKind::Inside,
    );
    let arm = size * 0.17;
    let center = rect.center();
    let icon = Stroke::new((size * 0.05).clamp(1.75, 2.25), theme.foreground);
    painter.line_segment(
        [center + Vec2::new(-arm, -arm), center + Vec2::new(arm, arm)],
        icon,
    );
    painter.line_segment(
        [center + Vec2::new(-arm, arm), center + Vec2::new(arm, -arm)],
        icon,
    );
    if response.has_focus() {
        painter.add(crate::motion::rounded_shape(
            rect.expand(2.0),
            egui::epaint::CornerRadiusF32::same(f32::from(radius) + 2.0),
            Color32::TRANSPARENT,
            Stroke::new(2.0, theme.foreground.gamma_multiply(0.32)),
            egui::StrokeKind::Outside,
        ));
    }
    response
}

/// Blend two colors in gamma space using a clamped factor.
fn mix_color(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from(egui::Rgba::from(from) * (1.0 - t) + egui::Rgba::from(to) * t)
}

/// A low-alpha overlay of the foreground color for glass hover feedback.
fn ink_overlay(theme: &Theme, alpha: f32) -> Color32 {
    let [red, green, blue, _] = theme.foreground.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(red, green, blue, (alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

pub(crate) fn drag_offset(ctx: &Context, id: Id) -> f32 {
    ctx.data(|data| data.get_temp::<f32>(id.with("sheet-drag")))
        .unwrap_or(0.0)
}

pub(crate) fn set_drag_offset(ctx: &Context, id: Id, offset: f32) {
    ctx.data_mut(|data| {
        let key = id.with("sheet-drag");
        if offset == 0.0 {
            data.remove::<f32>(key);
        } else {
            data.insert_temp(key, offset);
        }
    });
}

/// Resolve the sheet's motion: an explicit override wins, then an explicit
/// context default, then Tide.
fn resolve_motion(motion: Option<LiquidStyle>, ctx: &Context) -> LiquidStyle {
    motion
        .or_else(|| LiquidStyle::explicit_context_default(ctx))
        .unwrap_or_else(LiquidStyle::tide)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_resolution_honours_override_then_context_then_tide() {
        let ctx = Context::default();
        let tide = LiquidStyle::tide();
        let resolved = resolve_motion(None, &ctx);
        assert_eq!(
            (
                resolved.transition,
                resolved.duration,
                resolved.damping,
                resolved.enabled
            ),
            (tide.transition, tide.duration, tide.damping, tide.enabled)
        );

        let context_default = LiquidStyle {
            duration: 1.25,
            ..LiquidStyle::pearl()
        };
        context_default.set_context_default(&ctx);
        let resolved = resolve_motion(None, &ctx);
        assert_eq!(resolved.transition, context_default.transition);
        assert_eq!(resolved.duration, 1.25);

        let explicit = LiquidStyle {
            duration: 0.75,
            ..LiquidStyle::droplet()
        };
        let resolved = resolve_motion(Some(explicit), &ctx);
        assert_eq!(resolved.transition, explicit.transition);
        assert_eq!(resolved.duration, 0.75);
    }
}
