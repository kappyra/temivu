//! Adaptive layout measured in logical points from the parent UI.
#![doc = include_str!("../docs/ADAPTIVE_LAYOUT.md")]

use crate::{Breakpoints, ViewportClass};
use egui::{Align, AsIdSalt, Layout, Pos2, Rect, Ui, UiBuilder, Vec2, vec2};

/// Space supplied by the current parent, bounded by the visible viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutConstraints {
    pub available: Vec2,
    /// Viewport after the host's safe-area insets.
    pub safe_area: Rect,
}

impl LayoutConstraints {
    pub fn read(ui: &Ui) -> Self {
        let safe_area = ui.ctx().content_rect();
        let available = ui.available_size().min(safe_area.size());
        Self {
            available: vec2(nonnegative(available.x), nonnegative(available.y)),
            safe_area,
        }
    }

    /// Classify the current container width, including nested panels.
    pub fn classify(self, breakpoints: Breakpoints) -> Result<ViewportClass, &'static str> {
        breakpoints.classify(self.available.x)
    }

    /// Center a width-bounded section in a vertically stacked parent.
    pub fn centered<R>(
        ui: &mut Ui,
        id: impl AsIdSalt,
        maximum_width: f32,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let available = Self::read(ui).available.x;
        let width = available.min(nonnegative(maximum_width));
        let origin = ui.available_rect_before_wrap().min;
        let start = origin + vec2((available - width) * 0.5, 0.0);
        let mut child = column(ui, id, start, width);
        let result = add(&mut child);
        let size = vec2(available, child.min_size().y);
        ui.advance_cursor_after_rect(Rect::from_min_size(origin, size));
        result
    }
}

/// A grid of equal-width columns that switches to fewer columns when needed.
/// Each child is drawn once, has its own ID, and is clipped to its column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveGrid {
    minimum: f32,
    maximum_columns: usize,
    spacing: Vec2,
}

/// A solved column layout. Use it for custom coordinates or ordinary egui widgets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridLayout {
    pub columns: usize,
    pub column_width: f32,
    pub gap: f32,
}

impl GridLayout {
    /// Horizontal offset of a cell in a left-to-right grid.
    pub fn column_x(self, index: usize) -> f32 {
        (index % self.columns.max(1)) as f32 * (self.column_width + self.gap)
    }
}

impl AdaptiveGrid {
    pub fn new(minimum_column_width: f32) -> Self {
        Self {
            minimum: nonnegative(minimum_column_width).max(1.0),
            maximum_columns: usize::MAX,
            spacing: Vec2::splat(12.0),
        }
    }

    pub fn max_columns(mut self, count: usize) -> Self {
        self.maximum_columns = count.max(1);
        self
    }

    pub fn spacing(mut self, spacing: Vec2) -> Self {
        self.spacing = vec2(nonnegative(spacing.x), nonnegative(spacing.y));
        self
    }

    pub fn layout(self, width: f32, count: usize) -> GridLayout {
        let width = nonnegative(width);
        let gap = self.spacing.x.min(width);
        let fits = ((f64::from(width) + f64::from(gap))
            / (f64::from(self.minimum) + f64::from(gap))) as usize;
        let columns = fits.max(1).min(self.maximum_columns).min(count.max(1));
        GridLayout {
            columns,
            column_width: ((width - (columns - 1) as f32 * gap) / columns as f32).max(0.0),
            gap,
        }
    }

    /// Use in a vertically stacked parent. Child widget IDs follow item indices.
    /// Changing the number of columns retains focus and widget state.
    pub fn show(
        self,
        ui: &mut Ui,
        id: impl AsIdSalt,
        count: usize,
        mut add: impl FnMut(&mut Ui, usize),
    ) -> GridLayout {
        let width = LayoutConstraints::read(ui).available.x;
        let grid = self.layout(width, count);
        let origin = ui.available_rect_before_wrap().min;
        let rtl = ui.layout().prefer_right_to_left();
        let id = ui.make_persistent_id(id);
        let mut top = origin.y;
        for first in (0..count).step_by(grid.columns) {
            let mut bottom = top;
            let end = first.saturating_add(grid.columns).min(count);
            for index in first..end {
                let x = grid.column_x(index);
                let x = if rtl {
                    width - grid.column_width - x
                } else {
                    x
                };
                let start = Pos2::new(origin.x + x, top);
                let mut child = column(ui, id.with(index), start, grid.column_width);
                add(&mut child, index);
                bottom = bottom.max(child.min_rect().bottom());
            }
            top = bottom + if end < count { self.spacing.y } else { 0.0 };
        }
        if count > 0 {
            ui.advance_cursor_after_rect(Rect::from_min_max(
                origin,
                Pos2::new(origin.x + width, top),
            ));
        }
        grid
    }
}

fn column(ui: &mut Ui, id: impl AsIdSalt, start: Pos2, width: f32) -> Ui {
    let rect = Rect::from_min_max(
        start,
        Pos2::new(start.x + width, ui.max_rect().bottom().max(start.y)),
    );
    let align = if ui.layout().prefer_right_to_left() {
        Align::Max
    } else {
        Align::Min
    };
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(rect)
            .layout(Layout::top_down(align)),
    );
    let mut clip = ui.clip_rect();
    clip.min.x = clip.min.x.max(rect.min.x);
    clip.max.x = clip.max.x.min(rect.max.x);
    child.set_clip_rect(clip);
    child.set_width(width);
    child
}

fn nonnegative(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// A measured Flexbox/Grid tree with the same available width as [`AdaptiveGrid`].
/// Enable the `adaptive-taffy` feature for this integration.
#[cfg(feature = "adaptive-taffy")]
pub fn taffy(ui: &mut Ui, id: egui::Id) -> egui_taffy::TuiInitializer<'_> {
    use egui_taffy::taffy::{AvailableSpace, Size};
    let width = LayoutConstraints::read(ui).available.x;
    egui_taffy::tui(ui, id)
        .reserve_width(width)
        .with_available_space(Size {
            width: AvailableSpace::Definite(width),
            height: AvailableSpace::MaxContent,
        })
}

#[cfg(feature = "adaptive-taffy")]
pub use egui_taffy;
