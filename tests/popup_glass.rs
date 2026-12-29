use egui::{Context, Rect, Shape, pos2, vec2};
use std::sync::Arc;
use temivu::{Glass, GlassRegion, GlassRenderer, Popover, Theme};

struct TestRenderer;

impl GlassRenderer for TestRenderer {
    fn callback(&self, region: GlassRegion) -> egui::PaintCallback {
        egui::PaintCallback {
            rect: region.rect,
            callback: Arc::new(region),
        }
    }
}

fn strength(shape: &Shape) -> Option<f32> {
    match shape {
        Shape::Callback(callback) => callback
            .callback
            .downcast_ref::<GlassRegion>()
            .map(|region| region.strength),
        Shape::Vec(shapes) => shapes.iter().find_map(strength),
        _ => None,
    }
}

#[test]
fn popup_glass_fades_in_and_out_with_the_surface() {
    let ctx = Context::default();
    let theme = Theme::light();
    theme.apply(&ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.2);
    Glass::set_context(&ctx, Some(Glass::soft_prism()));
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));

    let mut open;
    let mut open_strengths = Vec::new();
    let mut close_strengths = Vec::new();
    let mut last_strength = None;
    for index in 0..150 {
        let time = index as f64 / 60.0;
        open = (0.05..0.75).contains(&time);
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(500.0, 500.0))),
                ..Default::default()
            },
            |ui| {
                let anchor = ui.button("Open");
                Popover::new(egui::Id::unique("popup-glass"), "Options", &mut open)
                    .theme(&theme)
                    .width(240.0)
                    .show(&anchor, |ui| ui.label("Visible content"));
            },
        );
        output.textures_delta.clear();
        let strength = output
            .shapes
            .iter()
            .find_map(|entry| strength(&entry.shape));
        last_strength = strength;
        if open {
            open_strengths.push(strength);
        } else if time > 0.75
            && let Some(value) = strength
        {
            close_strengths.push(value);
        }
    }

    let open_peak = open_strengths
        .iter()
        .flatten()
        .copied()
        .fold(0.0_f32, f32::max);
    assert!(
        (open_peak - 1.0).abs() < 0.001,
        "the open popup should settle at full glass strength, got {open_peak}"
    );
    assert!(
        open_strengths
            .iter()
            .flatten()
            .any(|strength| (0.05..0.95).contains(strength)),
        "the opening backdrop should ramp instead of jumping to full strength"
    );
    assert!(
        close_strengths
            .iter()
            .any(|strength| *strength > 0.05 && *strength < 0.95),
        "the closing backdrop should fade with the popup instead of staying at full strength: \
         {close_strengths:?}"
    );
    assert_eq!(
        last_strength, None,
        "the closed popup should not leave a glass callback behind"
    );
}
