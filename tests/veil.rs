use egui::epaint::Mesh;
use egui::{Color32, Context, Frame, Id, Order, RawInput, Rect, Shape, pos2, vec2};
use std::sync::Arc;
use temivu::veil::Veil;
use temivu::{Glass, GlassMode, GlassProfile, GlassRegion, GlassRenderer, GlassTuning, Theme};

struct TestRenderer;

impl GlassRenderer for TestRenderer {
    fn callback(&self, region: GlassRegion) -> egui::PaintCallback {
        egui::PaintCallback {
            rect: region.rect,
            callback: Arc::new(region),
        }
    }
}

fn region(shape: &Shape) -> Option<&GlassRegion> {
    match shape {
        Shape::Callback(callback) => callback.callback.downcast_ref(),
        Shape::Vec(shapes) => shapes.iter().find_map(region),
        _ => None,
    }
}

fn input(viewport: Rect) -> RawInput {
    RawInput {
        screen_rect: Some(viewport),
        ..Default::default()
    }
}

fn viewport() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 360.0))
}

fn callbacks(output: &egui::FullOutput) -> Vec<&GlassRegion> {
    output
        .shapes
        .iter()
        .filter_map(|entry| region(&entry.shape))
        .collect()
}

fn approx(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 1.0e-4
}

fn assert_frost_dock(region: &GlassRegion) {
    assert_eq!(
        region.mode,
        GlassMode::Frost,
        "veil uses the diffuse material"
    );
    assert_eq!(
        region.profile,
        GlassProfile::Dock,
        "veil bands use the vertical dock profile"
    );
    assert_eq!(region.tint, 0.0, "veil adds no tint");
    assert_eq!(
        region.tuning,
        GlassTuning {
            blur: 2.0,
            refraction: 0.0,
            rim: 0.0,
        },
        "veil uses the strongest blur with no refraction and no rim"
    );
}

fn visible_rect_color(shape: &Shape) -> Option<Color32> {
    match shape {
        Shape::Rect(rect) if rect.fill.a() > 0 => Some(rect.fill),
        Shape::Vec(shapes) => shapes.iter().find_map(visible_rect_color),
        _ => None,
    }
}

#[test]
fn renderer_paints_top_and_bottom_callbacks_without_a_visible_frame() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let screen = viewport();
    let mut output = ctx.run_ui(input(screen), |ui| {
        Veil::new(&theme)
            .top(72.0)
            .bottom(56.0)
            .strength(0.8)
            .softness(24.0)
            .paint(ui);
    });
    output.textures_delta.clear();

    // The live veil contributes only glass callbacks: no frame fill, no rim
    // mesh, no tint rectangle and no shadow shape.
    assert!(
        !output.shapes.is_empty(),
        "the live veil should paint glass callbacks"
    );
    for entry in &output.shapes {
        assert!(
            matches!(entry.shape, Shape::Callback(_)),
            "the live veil must only emit callbacks, found {:?}",
            entry.shape
        );
        assert_eq!(visible_rect_color(&entry.shape), None);
    }

    let regions = callbacks(&output);
    let top: Vec<_> = regions
        .iter()
        .copied()
        .filter(|region| region.rect.center().y < 90.0)
        .collect();
    let bottom: Vec<_> = regions
        .iter()
        .copied()
        .filter(|region| region.rect.center().y > 280.0)
        .collect();
    assert!(!top.is_empty(), "top band callbacks");
    assert!(!bottom.is_empty(), "bottom band callbacks");
    assert_eq!(
        top.len() + bottom.len(),
        regions.len(),
        "callbacks belong to one of the two bands"
    );
    for region in &regions {
        assert_frost_dock(region);
        assert!(screen.contains_rect(region.rect));
        assert_eq!(region.rect.left(), 0.0);
        assert_eq!(region.rect.right(), 400.0);
        assert!(
            (0.0..=0.8).contains(&region.strength),
            "strength is scaled by the band opacity"
        );
    }
    for region in &top {
        assert!(
            region.rect.top() >= 0.0 && region.rect.bottom() <= 72.0,
            "top callbacks stay inside the top band: {:?}",
            region.rect
        );
    }
    for region in &bottom {
        assert!(
            region.rect.top() >= 304.0 && region.rect.bottom() <= 360.0,
            "bottom callbacks stay inside the bottom band: {:?}",
            region.rect
        );
    }

    // Solid part of the top band: 72 - 24 soft points = 48 points.
    let top_solid = top
        .iter()
        .find(|region| approx(region.strength, 0.8))
        .expect("top band has a full-strength solid callback");
    assert_eq!(top_solid.rect.top(), 0.0);
    assert_eq!(top_solid.rect.bottom(), 48.0);

    // Solid part of the bottom band: 56 - 24 soft points = 32 points.
    let bottom_solid = bottom
        .iter()
        .find(|region| approx(region.strength, 0.8))
        .expect("bottom band has a full-strength solid callback");
    assert_eq!(bottom_solid.rect.top(), 328.0);
    assert_eq!(bottom_solid.rect.bottom(), 360.0);

    // The soft edge is a progressive falloff, not a second hard band: each
    // band has four strips whose strength decreases towards the inner edge.
    let mut top_soft: Vec<_> = top
        .iter()
        .copied()
        .filter(|region| region.strength < 0.79)
        .collect();
    top_soft.sort_by(|a, b| a.rect.top().total_cmp(&b.rect.top()));
    assert_eq!(top_soft.len(), 4, "top band has four feathered strips");
    assert!(
        top_soft
            .windows(2)
            .all(|pair| pair[0].strength > pair[1].strength),
        "top soft strips fade towards the inner edge: {:?}",
        top_soft.iter().map(|r| r.strength).collect::<Vec<_>>()
    );
    let threshold = 0.8 * 0.5;
    assert!(top_soft.iter().any(|region| region.strength < threshold));
    // Strips tile the soft span without gaps.
    assert_eq!(top_soft.first().unwrap().rect.top(), 48.0);
    assert_eq!(top_soft.last().unwrap().rect.bottom(), 72.0);
    for pair in top_soft.windows(2) {
        assert_eq!(pair[0].rect.bottom(), pair[1].rect.top());
    }

    let mut bottom_soft: Vec<_> = bottom
        .iter()
        .copied()
        .filter(|region| region.strength < 0.79)
        .collect();
    bottom_soft.sort_by(|a, b| a.rect.top().total_cmp(&b.rect.top()));
    assert_eq!(
        bottom_soft.len(),
        4,
        "bottom band has four feathered strips"
    );
    assert!(
        bottom_soft
            .windows(2)
            .all(|pair| pair[0].strength < pair[1].strength),
        "bottom soft strips grow towards the viewport edge: {:?}",
        bottom_soft.iter().map(|r| r.strength).collect::<Vec<_>>()
    );
    assert_eq!(bottom_soft.first().unwrap().rect.top(), 304.0);
    assert_eq!(bottom_soft.last().unwrap().rect.bottom(), 328.0);
    for pair in bottom_soft.windows(2) {
        assert_eq!(pair[0].rect.bottom(), pair[1].rect.top());
    }
}

#[test]
fn hard_edge_and_strength_scale_the_callbacks() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let screen = viewport();
    let mut output = ctx.run_ui(input(screen), |ui| {
        ui.multiply_opacity(0.5);
        Veil::new(&theme)
            .top(40.0)
            .bottom(30.0)
            .strength(0.6)
            .softness(0.0)
            .paint(ui);
    });
    output.textures_delta.clear();
    let regions = callbacks(&output);
    assert_eq!(regions.len(), 2, "softness 0 paints one callback per band");
    let top = regions
        .iter()
        .find(|region| region.rect.top() == 0.0)
        .expect("top callback");
    let bottom = regions
        .iter()
        .find(|region| region.rect.bottom() == 360.0)
        .expect("bottom callback");
    assert_eq!(top.rect.bottom(), 40.0);
    assert_eq!(bottom.rect.top(), 330.0);
    // Strength combines the veil strength with the painter opacity, matching
    // how Glass renders its own callbacks.
    assert!(approx(top.strength, 0.3), "top strength {}", top.strength);
    assert!(
        approx(bottom.strength, 0.3),
        "bottom strength {}",
        bottom.strength
    );
    assert_frost_dock(top);
    assert_frost_dock(bottom);
}

#[test]
fn narrow_softness_adapts_strip_count_and_never_drops_the_edge() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let screen = viewport();

    // 10 points of softness become two 5-point strips: each strip must be at
    // least four points tall for the glass region to be accepted.
    let mut output = ctx.run_ui(input(screen), |ui| {
        Veil::new(&theme).top(40.0).softness(10.0).paint(ui);
    });
    output.textures_delta.clear();
    let mut regions = callbacks(&output);
    regions.sort_by(|a, b| a.rect.top().total_cmp(&b.rect.top()));
    assert_eq!(regions.len(), 3, "solid slice plus two feather strips");
    assert_eq!(
        regions[0].rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 30.0))
    );
    assert_eq!(
        regions[1].rect,
        Rect::from_min_max(pos2(0.0, 30.0), pos2(400.0, 35.0))
    );
    assert_eq!(
        regions[2].rect,
        Rect::from_min_max(pos2(0.0, 35.0), pos2(400.0, 40.0))
    );
    assert!(approx(regions[1].strength, 0.75));
    assert!(approx(regions[2].strength, 0.25));
    for region in &regions {
        assert_frost_dock(region);
        assert!(
            region.rect.height() >= 4.0,
            "every callback must respect the glass minimum region size"
        );
    }
    for pair in regions.windows(2) {
        assert_eq!(pair[0].rect.bottom(), pair[1].rect.top());
    }

    // A feather narrower than the four-point minimum cannot be a callback;
    // the live path keeps the blur solid across the whole band.
    let mut output = ctx.run_ui(input(screen), |ui| {
        Veil::new(&theme).top(40.0).softness(3.0).paint(ui);
    });
    output.textures_delta.clear();
    let regions = callbacks(&output);
    assert_eq!(regions.len(), 1);
    assert_eq!(
        regions[0].rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 40.0))
    );
    assert!(approx(regions[0].strength, 1.0));
}

#[test]
fn fallback_without_a_renderer_paints_a_theme_background_gradient() {
    let ctx = Context::default();
    let theme = Theme::dark();
    let screen = viewport();
    let mut output = ctx.run_ui(input(screen), |ui| {
        Veil::new(&theme)
            .top(80.0)
            .bottom(60.0)
            .strength(0.75)
            .softness(24.0)
            .paint(ui);
    });
    output.textures_delta.clear();
    assert!(
        callbacks(&output).is_empty(),
        "no renderer means no glass callbacks"
    );
    for entry in &output.shapes {
        assert_eq!(
            visible_rect_color(&entry.shape),
            None,
            "the fallback paints no opaque frame or fill"
        );
    }

    let meshes: Vec<&Mesh> = output
        .shapes
        .iter()
        .filter_map(|entry| match &entry.shape {
            Shape::Mesh(mesh) => Some(&**mesh),
            _ => None,
        })
        .collect();
    assert_eq!(meshes.len(), 2, "one gradient mesh per band");
    assert!(meshes.iter().all(|mesh| mesh.is_valid()));

    let background = theme.background.to_srgba_unmultiplied();
    let vertex_alpha = |mesh: &Mesh, y: f32| -> Vec<u8> {
        mesh.vertices
            .iter()
            .filter(|vertex| (vertex.pos.y - y).abs() < 0.01)
            .map(|vertex| vertex.color.a())
            .collect()
    };

    let top = meshes
        .iter()
        .find(|mesh| mesh.vertices.iter().all(|v| v.pos.y <= 80.01))
        .expect("top gradient mesh");
    let bottom = meshes
        .iter()
        .find(|mesh| mesh.vertices.iter().all(|v| v.pos.y >= 299.99))
        .expect("bottom gradient mesh");

    // Every gradient vertex keeps the theme background hue. Only its alpha
    // changes, so the scrim belongs to the theme instead of an arbitrary tint.
    for mesh in [top, bottom] {
        for vertex in &mesh.vertices {
            let [r, g, b, a] = vertex.color.to_srgba_unmultiplied();
            if a > 0 {
                assert!(
                    (r as i32 - background[0] as i32).abs() <= 1
                        && (g as i32 - background[1] as i32).abs() <= 1
                        && (b as i32 - background[2] as i32).abs() <= 1,
                    "gradient color {r},{g},{b} should match theme background {background:?}"
                );
            }
            assert!(a < 255, "the fallback is a scrim, not an opaque fill");
            assert!(vertex.pos.x == 0.0 || vertex.pos.x == 400.0);
            assert!(screen.contains(vertex.pos));
        }
    }

    // Outer edge: strength 0.75 * scrim 0.85 -> alpha 163. Inner edge: 0.
    let top_outer = vertex_alpha(top, 0.0);
    let top_inner = vertex_alpha(top, 80.0);
    assert!(!top_outer.is_empty() && top_outer.iter().all(|&a| a == 163));
    assert!(!top_inner.is_empty() && top_inner.iter().all(|&a| a == 0));
    let top_solid = vertex_alpha(top, 56.0);
    assert!(
        !top_solid.is_empty() && top_solid.iter().all(|&a| a == 163),
        "solid part of the top band stays at the scrim opacity"
    );
    let top_soft: Vec<u8> = top.vertices.iter().map(|v| v.color.a()).collect();
    assert!(
        top_soft.iter().any(|&a| a > 0 && a < 163),
        "the soft edge interpolates between solid and transparent"
    );

    let bottom_outer = vertex_alpha(bottom, 360.0);
    let bottom_inner = vertex_alpha(bottom, 300.0);
    assert!(!bottom_outer.is_empty() && bottom_outer.iter().all(|&a| a == 163));
    assert!(!bottom_inner.is_empty() && bottom_inner.iter().all(|&a| a == 0));
    let bottom_solid = vertex_alpha(bottom, 324.0);
    assert!(
        !bottom_solid.is_empty() && bottom_solid.iter().all(|&a| a == 163),
        "solid part of the bottom band stays at the scrim opacity"
    );

    // `scrim` scales only the fallback gradient: strength 1.0 * scrim 0.5.
    let mut output = ctx.run_ui(input(screen), |ui| {
        Veil::new(&theme)
            .top(40.0)
            .strength(1.0)
            .softness(20.0)
            .scrim(0.5)
            .paint(ui);
    });
    output.textures_delta.clear();
    let mesh = output
        .shapes
        .iter()
        .find_map(|entry| match &entry.shape {
            Shape::Mesh(mesh) => Some(&**mesh),
            _ => None,
        })
        .expect("fallback mesh with custom scrim");
    let outer = mesh
        .vertices
        .iter()
        .filter(|vertex| vertex.pos.y == 0.0)
        .map(|vertex| vertex.color.a())
        .max()
        .expect("outer gradient row");
    assert_eq!(outer, 128, "scrim 0.5 of an opaque theme background");
}

#[test]
fn invalid_negative_and_zero_dimensions_paint_nothing_and_do_not_panic() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let screen = viewport();
    let cases = [
        Veil::new(&theme).top(-12.0).bottom(-4.0),
        Veil::new(&theme).top(f32::NAN).bottom(f32::INFINITY),
        Veil::new(&theme).top(f32::NEG_INFINITY).bottom(f32::NAN),
        Veil::new(&theme).top(0.0).bottom(0.0),
        Veil::new(&theme).top(80.0).bottom(80.0).strength(0.0),
        Veil::new(&theme).top(80.0).bottom(80.0).strength(f32::NAN),
        Veil::new(&theme)
            .top(80.0)
            .bottom(80.0)
            .softness(f32::NAN)
            .strength(0.0),
        Veil::new(&theme).top(80.0).bottom(80.0).rect(Rect::NOTHING),
    ];
    for veil in cases {
        let mut output = ctx.run_ui(input(screen), |ui| {
            veil.paint(ui);
        });
        output.textures_delta.clear();
        assert!(
            callbacks(&output).is_empty(),
            "invalid veil painted a callback"
        );
        assert!(
            output
                .shapes
                .iter()
                .all(|entry| visible_rect_color(&entry.shape).is_none()),
            "invalid veil painted a visible fill"
        );

        let mut output = ctx.run_ui(input(screen), |ui| {
            veil.paint_overlay(ui.ctx());
        });
        output.textures_delta.clear();
        assert!(
            callbacks(&output).is_empty(),
            "invalid overlay veil painted a callback"
        );
        assert!(
            output
                .shapes
                .iter()
                .all(|entry| visible_rect_color(&entry.shape).is_none()),
            "invalid overlay veil painted a visible fill"
        );
    }
}

#[test]
fn oversized_bands_are_clamped_to_the_viewport_and_custom_rects_are_respected() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let screen = viewport();

    let mut output = ctx.run_ui(input(screen), |ui| {
        Veil::new(&theme)
            .top(10_000.0)
            .bottom(10_000.0)
            .softness(0.0)
            .paint(ui);
    });
    output.textures_delta.clear();
    let regions = callbacks(&output);
    assert_eq!(regions.len(), 2);
    for region in &regions {
        assert!(screen.contains_rect(region.rect));
        assert_eq!(region.rect.width(), 400.0);
        assert_eq!(region.rect.height(), 360.0);
    }

    // A custom rectangle attaches the bands to that rectangle, not the screen.
    let custom = Rect::from_min_max(pos2(50.0, 40.0), pos2(250.0, 200.0));
    let mut output = ctx.run_ui(input(screen), |ui| {
        Veil::new(&theme)
            .top(30.0)
            .bottom(24.0)
            .softness(0.0)
            .rect(custom)
            .paint(ui);
    });
    output.textures_delta.clear();
    let regions = callbacks(&output);
    assert_eq!(regions.len(), 2);
    let top = regions
        .iter()
        .find(|region| region.rect.top() == 40.0)
        .expect("top band starts at the custom rect");
    let bottom = regions
        .iter()
        .find(|region| region.rect.bottom() == 200.0)
        .expect("bottom band ends at the custom rect");
    assert_eq!(
        top.rect,
        Rect::from_min_max(pos2(50.0, 40.0), pos2(250.0, 70.0))
    );
    assert_eq!(
        bottom.rect,
        Rect::from_min_max(pos2(50.0, 176.0), pos2(250.0, 200.0))
    );
}

#[test]
fn inline_paint_is_clipped_to_the_current_clip_rectangle() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let screen = viewport();
    let clip = Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 100.0));
    let mut output = ctx.run_ui(input(screen), |ui| {
        ui.set_clip_rect(clip);
        Veil::new(&theme)
            .top(80.0)
            .bottom(80.0)
            .softness(0.0)
            .paint(ui);
    });
    output.textures_delta.clear();
    let regions = callbacks(&output);
    assert_eq!(
        regions.len(),
        1,
        "the bottom band lies outside the clip and must be skipped"
    );
    let region = regions[0];
    assert!(
        clip.contains_rect(region.rect),
        "callback clipped: {:?}",
        region.rect
    );
    assert_eq!(
        region.rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 80.0))
    );
    assert_frost_dock(region);
}

#[test]
fn show_paints_the_veil_between_content_below_and_content_above() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let screen = viewport();
    let mut output = ctx.run_ui(input(screen), |ui| {
        ui.painter()
            .rect_filled(screen, 0.0, Color32::from_rgb(24, 120, 64));
        let response = Veil::new(&theme).top(64.0).softness(0.0).show(ui, |ui| {
            ui.label("Header");
            42
        });
        assert_eq!(response.inner, 42);
    });
    output.textures_delta.clear();

    let green = output
        .shapes
        .iter()
        .position(|entry| {
            matches!(
                &entry.shape,
                Shape::Rect(rect) if rect.fill == Color32::from_rgb(24, 120, 64)
            )
        })
        .expect("content beneath the veil");
    let callback = output
        .shapes
        .iter()
        .position(|entry| region(&entry.shape).is_some())
        .expect("veil callback");
    let text = output
        .shapes
        .iter()
        .position(|entry| matches!(entry.shape, Shape::Text(_)))
        .expect("content above the veil");
    assert!(
        green < callback && callback < text,
        "show must paint below-content, veil, then header content; got {green}, {callback}, {text}"
    );
    let regions = callbacks(&output);
    assert_eq!(regions.len(), 1);
    let band = regions[0];
    assert_eq!(
        band.rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 64.0))
    );
    assert_frost_dock(band);
}

#[test]
fn overlay_sits_above_an_open_menu_and_keeps_it_interactive() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let menu_fill = Color32::from_rgb(210, 42, 42);
    let mut harness = Harness::builder()
        .with_size(vec2(400.0, 300.0))
        .build_ui_state(
            |ui, clicks: &mut usize| {
                let theme = Theme::light();
                // Paint the veil before the menu on purpose: the overlay layer
                // is ordered after foreground areas, so it still ends up on
                // top of the open menu.
                Veil::new(&theme)
                    .top(120.0)
                    .softness(0.0)
                    .paint_overlay(ui.ctx());
                egui::Area::new(Id::unique("open-menu"))
                    .order(Order::Foreground)
                    .fixed_pos(pos2(96.0, 28.0))
                    .show(ui.ctx(), |ui| {
                        Frame::new()
                            .fill(menu_fill)
                            .inner_margin(10)
                            .show(ui, |ui| {
                                if temivu::Button::new("Menu action", &theme)
                                    .show(ui)
                                    .clicked()
                                {
                                    *clicks += 1;
                                }
                            });
                    });
            },
            0usize,
        );
    Glass::set_renderer(&harness.ctx, Some(Arc::new(TestRenderer)));
    harness.run();

    let shapes = &harness.output().shapes;
    let menu = shapes
        .iter()
        .position(|entry| matches!(&entry.shape, Shape::Rect(rect) if rect.fill == menu_fill))
        .expect("the open menu paints its surface");
    let callback = shapes
        .iter()
        .position(|entry| region(&entry.shape).is_some())
        .expect("the veil paints a callback");
    assert!(
        menu < callback,
        "the overlay veil must paint after the open menu: menu {menu}, veil {callback}"
    );
    let regions = callbacks(harness.output());
    assert!(
        regions
            .iter()
            .all(|region| region.rect.top() >= 0.0 && region.rect.bottom() <= 120.0),
        "the top band covers the menu area"
    );
    assert!(
        regions
            .iter()
            .all(|region| region.profile == GlassProfile::Dock)
    );

    // The menu remains a real, enabled widget: clicking it through the band
    // still activates it, because the veil registers no interaction.
    harness.get_by_label("Menu action").click();
    harness.run();
    assert_eq!(
        *harness.state(),
        1,
        "the veil must not intercept input aimed at the open menu"
    );
    assert!(
        callbacks(harness.output())
            .iter()
            .any(|region| region.rect.bottom() <= 120.0),
        "the veil keeps painting after the click"
    );
}

#[test]
fn order_can_keep_foreground_menus_above_the_veil() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let screen = viewport();
    let menu_fill = Color32::from_rgb(30, 90, 200);
    let render = || {
        ctx.run_ui(input(screen), |ui| {
            Veil::new(&theme)
                .top(90.0)
                .softness(0.0)
                .order(Order::Middle)
                .paint_overlay(ui.ctx());
            egui::Area::new(Id::unique("foreground-menu"))
                .order(Order::Foreground)
                .fixed_pos(pos2(80.0, 20.0))
                .fade_in(false)
                .show(ui.ctx(), |ui| {
                    Frame::new().fill(menu_fill).inner_margin(8).show(ui, |ui| {
                        ui.label("Foreground menu");
                    });
                });
        })
    };
    // The first pass lets the freshly created foreground area settle.
    let mut warmup = render();
    warmup.textures_delta.clear();
    let mut output = render();
    output.textures_delta.clear();
    let menu = output
        .shapes
        .iter()
        .position(|entry| matches!(&entry.shape, Shape::Rect(rect) if rect.fill == menu_fill))
        .expect("the foreground menu paints its surface");
    let veil = output
        .shapes
        .iter()
        .position(|entry| region(&entry.shape).is_some())
        .expect("the veil paints a callback");
    assert!(
        veil < menu,
        "a Middle-order veil must paint below foreground menus: veil {veil}, menu {menu}"
    );
    let regions = callbacks(&output);
    assert_eq!(regions.len(), 1);
    assert_eq!(
        regions[0].rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 90.0))
    );
    assert_frost_dock(regions[0]);
}

#[test]
fn overlay_does_not_intercept_clicks_on_plain_content_under_a_band() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let mut harness = Harness::builder()
        .with_size(vec2(360.0, 240.0))
        .build_ui_state(
            |ui, clicks: &mut usize| {
                let theme = Theme::light();
                if temivu::Button::new("Under the band", &theme)
                    .show(ui)
                    .clicked()
                {
                    *clicks += 1;
                }
                // Top and bottom bands, both drawn after the button.
                Veil::new(&theme)
                    .top(96.0)
                    .bottom(80.0)
                    .paint_overlay(ui.ctx());
            },
            0usize,
        );
    Glass::set_renderer(&harness.ctx, Some(Arc::new(TestRenderer)));
    harness.run();

    let regions = callbacks(harness.output());
    let top = regions
        .iter()
        .filter(|region| region.rect.center().y < 96.0)
        .count();
    let bottom = regions
        .iter()
        .filter(|region| region.rect.center().y > 160.0)
        .count();
    assert!(top > 0, "top band callbacks present");
    assert!(bottom > 0, "bottom band callbacks present");

    harness.get_by_label("Under the band").click();
    harness.run();
    assert_eq!(
        *harness.state(),
        1,
        "the button under the band still clicks"
    );
}
