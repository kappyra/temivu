use super::rubber_band;
use crate::MotionSettings;
use egui::{AsIdSalt, IdSalt, Rect, ScrollArea, Ui, UiBuilder, Vec2, scroll_area};

/// Limits the displayed stretch of egui's spring on both scroll axes.
/// Normal scrolling, wheel chaining, and scrollbar input use the host scroll area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringOverscroll {
    /// Upper bound in logical points.
    pub max_distance: f32,
    /// Additional cap as a fraction of the visible viewport.
    pub viewport_fraction: f32,
    /// Initial visual response to egui's rubber-band displacement.
    pub response: f32,
}

impl Default for SpringOverscroll {
    fn default() -> Self {
        Self {
            max_distance: 48.0,
            viewport_fraction: 0.085,
            response: 0.72,
        }
    }
}

impl SpringOverscroll {
    /// Compress an overscrolled offset without changing the normal scroll range.
    pub fn displacement(self, overflow: f32, viewport_extent: f32) -> f32 {
        let limit = self
            .max_distance
            .min(viewport_extent * self.viewport_fraction);
        rubber_band(overflow * self.response.clamp(0.0, 1.0), limit)
    }

    pub fn show<R>(
        self,
        ui: &mut Ui,
        id: impl AsIdSalt,
        area: ScrollArea,
        motion: MotionSettings,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> scroll_area::ScrollAreaOutput<R> {
        self.show_viewport(ui, id, area, motion, |ui, _| add(ui))
    }

    /// The viewport coordinates follow the displayed content for virtualization.
    /// Use the returned state's clamped offset for scroll progress.
    pub fn show_viewport<R>(
        self,
        ui: &mut Ui,
        id: impl AsIdSalt,
        area: ScrollArea,
        motion: MotionSettings,
        add: impl FnOnce(&mut Ui, Rect) -> R,
    ) -> scroll_area::ScrollAreaOutput<R> {
        let id = IdSalt::new(id);
        ui.scope_builder(UiBuilder::new().id_salt(id), |ui| {
            let salt = "spring-scroll-area";
            let prior =
                scroll_area::State::load(ui.ctx(), ui.make_persistent_id(IdSalt::new(salt)));
            let animate = motion.animations_enabled(ui.ctx()) && ui.style().animation_time > 0.0;
            let kinetic = &mut ui.spacing_mut().scroll.kinetic;
            if !animate {
                kinetic.rubber_band = false;
                kinetic.decay_time = 0.0;
            }
            let elastic = animate && kinetic.rubber_band;
            area.id_salt(salt).show_viewport(ui, |ui, viewport| {
                // egui paints the offset it had at the beginning of this pass.
                // An explicitly supplied offset can differ from its stored state.
                let raw = prior
                    .filter(|state| state.unclamped_offset() == viewport.min.to_vec2())
                    .map_or(Vec2::ZERO, |state| state.overscroll());
                let display = if elastic {
                    egui::vec2(
                        self.displacement(raw.x, viewport.width()),
                        self.displacement(raw.y, viewport.height()),
                    )
                } else {
                    Vec2::ZERO
                };
                let correction = raw - display;
                // Lay out at the displayed position so the hit targets move
                // with the paint. Report the unshifted size to the scroll area.
                let layout = ui.available_rect_before_wrap().translate(correction);
                let mut content =
                    ui.new_child(UiBuilder::new().id_salt("spring-content").max_rect(layout));
                let result = add(&mut content, viewport.translate(-correction));
                ui.advance_cursor_after_rect(content.min_rect().translate(-correction));
                result
            })
        })
        .inner
    }
}
