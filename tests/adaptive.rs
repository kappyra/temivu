use egui::{Align, Layout, RawInput, Rect, Sense, UiBuilder, pos2, vec2};
use temivu::{AdaptiveGrid, LayoutConstraints};

#[test]
fn grid_wraps_within_a_nested_parent_and_preserves_item_ids() {
    let ctx = egui::Context::default();
    let grid = AdaptiveGrid::new(140.0).max_columns(3);
    let layout_at = |width: f32| {
        let mut items = Vec::new();
        let mut parent_rect = Rect::NOTHING;
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 600.0))),
                ..Default::default()
            },
            |ui| {
                let mut parent = ui.new_child(
                    UiBuilder::new()
                        .id_salt("sidebar")
                        .max_rect(Rect::from_min_size(pos2(20.0, 10.0), vec2(width, 500.0))),
                );
                parent_rect = parent.max_rect();
                assert_eq!(LayoutConstraints::read(&parent).available.x, width);
                grid.show(&mut parent, "actions", 3, |ui, _| {
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                    assert!(
                        ui.clip_rect().expand(0.5).contains_rect(rect),
                        "{rect:?} outside {:?}",
                        ui.clip_rect()
                    );
                    items.push((response.id, rect));
                });
            },
        );
        output.textures_delta.clear();
        assert_eq!(items.len(), 3);
        assert!(
            items
                .iter()
                .all(|(_, rect)| parent_rect.contains_rect(*rect))
        );
        items
    };
    let narrow = layout_at(250.0);
    let wide = layout_at(500.0);
    assert!(
        narrow
            .windows(2)
            .all(|pair| pair[0].1.bottom() < pair[1].1.top())
    );
    assert!(
        wide.windows(2)
            .all(|pair| pair[0].1.right() < pair[1].1.left())
    );
    assert!(narrow.iter().zip(wide).all(|(from, to)| from.0 == to.0));
}

#[test]
fn centered_content_and_rtl_columns_respect_parent_edges() {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(Default::default(), |ui| {
        let bounds = Rect::from_min_size(pos2(15.0, 10.0), vec2(540.0, 320.0));
        let mut parent = ui.new_child(
            UiBuilder::new()
                .max_rect(bounds)
                .layout(Layout::top_down(Align::Max)),
        );
        LayoutConstraints::centered(&mut parent, "content", 340.0, |ui| {
            let left = ui.max_rect().left();
            assert_eq!(left, bounds.left() + 100.0);
            AdaptiveGrid::new(140.0).show(ui, "rtl", 2, |ui, index| {
                if index == 0 {
                    assert_eq!(ui.max_rect().right(), left + 340.0);
                } else {
                    assert_eq!(ui.max_rect().left(), left);
                }
            });
        });
    });
    output.textures_delta.clear();
}

#[test]
fn overscroll_resistance_grows_and_is_bounded_on_both_axes() {
    let effect = temivu::effects::SpringOverscroll::default();
    for (extent, cap) in [(320.0, 27.2), (1200.0, 48.0)] {
        assert_eq!(effect.displacement(0.0, extent), 0.0);
        assert_eq!(
            effect.displacement(100.0, extent),
            -effect.displacement(-100.0, extent)
        );
        let near = effect.displacement(20.0, extent);
        let farther = effect.displacement(40.0, extent);
        assert!(near > 0.0 && farther > near && farther - near < near);
        assert!(effect.displacement(100_000.0, extent) <= cap);
        assert!(effect.displacement(-100_000.0, extent) >= -cap);
    }
    assert_eq!(effect.displacement(100.0, 0.0), 0.0);
}
