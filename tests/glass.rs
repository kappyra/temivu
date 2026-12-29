use egui::{Color32, Context, Frame, Rect, Shape, TextureId, pos2, vec2};
use std::sync::Arc;
use temivu::{
    Dialog, Glass, GlassBackdrop, GlassMode, GlassRegion, GlassRenderer, GlassTuning, Theme,
};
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

#[derive(Default)]
struct PaintedGlass {
    fill: Color32,
    stroke: egui::Stroke,
    region: Option<GlassRegion>,
    vertices: Vec<egui::epaint::Vertex>,
}

fn rect_fill(shape: &Shape, target: Rect) -> Option<Color32> {
    match shape {
        Shape::Rect(rect) if rect.rect == target => Some(rect.fill),
        Shape::Vec(shapes) => shapes.iter().find_map(|shape| rect_fill(shape, target)),
        _ => None,
    }
}

fn rect_stroke(shape: &Shape, target: Rect) -> Option<egui::Stroke> {
    match shape {
        Shape::Rect(rect) if rect.rect == target => Some(rect.stroke),
        Shape::Vec(shapes) => shapes.iter().find_map(|shape| rect_stroke(shape, target)),
        _ => None,
    }
}

fn collect_vertices(shape: &Shape, out: &mut Vec<egui::epaint::Vertex>) {
    match shape {
        Shape::Mesh(mesh) => out.extend(mesh.vertices.iter().cloned()),
        Shape::Vec(shapes) => {
            for shape in shapes {
                collect_vertices(shape, out);
            }
        }
        _ => {}
    }
}

/// Paint one glass surface without content and collect the frame, callback
/// region and every rim vertex it produced.
fn paint_glass(
    ctx: &Context,
    theme: &Theme,
    glass: Glass,
    rect: Rect,
    frame: Frame,
) -> PaintedGlass {
    let mut output = ctx.run_ui(Default::default(), |ui| {
        glass.paint(ui.painter(), theme, rect, frame, None);
    });
    output.textures_delta.clear();
    let mut painted = PaintedGlass::default();
    let mut found_fill = false;
    let mut found_stroke = false;
    for entry in &output.shapes {
        if !found_fill && let Some(fill) = rect_fill(&entry.shape, rect) {
            painted.fill = fill;
            found_fill = true;
        }
        if !found_stroke && let Some(stroke) = rect_stroke(&entry.shape, rect) {
            painted.stroke = stroke;
            found_stroke = true;
        }
        if painted.region.is_none() {
            painted.region = region(&entry.shape).copied();
        }
        collect_vertices(&entry.shape, &mut painted.vertices);
    }
    assert!(found_fill, "glass paints its frame rect");
    assert!(found_stroke, "glass frame carries a stroke");
    painted
}

fn red_fill_alpha(shape: &Shape) -> Option<u8> {
    let color = match shape {
        Shape::Rect(rect) => rect.fill,
        Shape::Path(path) => path.fill,
        Shape::Vec(shapes) => return shapes.iter().find_map(red_fill_alpha),
        _ => return None,
    };
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    (r > 180 && g < 40 && b < 40).then_some(a)
}

fn droplet_dialog_setup(ctx: &Context) -> (Theme, Frame) {
    let theme = Theme::light();
    theme.apply(ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.2);
    let frame = Frame::new()
        .fill(Color32::from_rgb(210, 12, 20))
        .inner_margin(16)
        .corner_radius(24);
    (theme, frame)
}

fn render_droplet_dialog(
    ctx: &Context,
    theme: &Theme,
    frame: Frame,
    id: &str,
    time: f64,
    open: bool,
) -> (Option<u8>, Option<f32>) {
    let mut open = open;
    let mut output = ctx.run_ui(
        egui::RawInput {
            time: Some(time),
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(480.0, 420.0))),
            ..Default::default()
        },
        |ui| {
            Dialog::new(egui::Id::unique(id), "Example")
                .theme(theme)
                .source(Rect::from_center_size(pos2(230.0, 210.0), vec2(44.0, 44.0)))
                .frame(frame)
                .show(ui.ctx(), &mut open, |ui| {
                    ui.set_width(160.0);
                    ui.label("Apply");
                });
        },
    );
    output.textures_delta.clear();
    let fill = output
        .shapes
        .iter()
        .find_map(|entry| red_fill_alpha(&entry.shape));
    let backdrop = output
        .shapes
        .iter()
        .find_map(|entry| region(&entry.shape))
        .map(|glass| glass.strength);
    (fill, backdrop)
}

#[test]
fn glass_frame_wraps_arbitrary_content_and_preserves_its_bounds() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let frame = Frame::new()
        .fill(Color32::WHITE)
        .corner_radius(18)
        .inner_margin(12);
    let soft = Glass::soft_prism();
    assert_eq!(Glass::default().tuning(), GlassTuning::default());
    assert_eq!(soft.tuning(), GlassTuning::default());
    let tuned = soft.with_tuning(GlassTuning {
        blur: 3.0,
        refraction: f32::NAN,
        rim: 0.0,
    });
    let mut output = ctx.run_ui(Default::default(), |ui| {
        ui.scope(|ui| {
            ui.multiply_opacity(0.45);
            tuned.show(
                ui,
                &Theme::light(),
                frame,
                temivu::GlassProfile::Dock,
                |ui| {
                    ui.allocate_space(vec2(120.0, 40.0));
                    ui.label("Custom content");
                },
            );
        });
    });
    output.textures_delta.clear();
    let (index, backdrop) = output
        .shapes
        .iter()
        .enumerate()
        .find_map(|(index, entry)| region(&entry.shape).map(|backdrop| (index, backdrop)))
        .expect("live glass backdrop");
    assert_eq!(backdrop.mode, GlassMode::SoftPrism);
    assert_eq!(backdrop.profile, temivu::GlassProfile::Dock);
    assert_eq!(backdrop.strength, 0.45);
    assert_eq!(
        backdrop.tuning,
        GlassTuning {
            blur: 2.0,
            refraction: 1.0,
            rim: 0.0
        }
    );
    assert!(backdrop.rect.width() >= 144.0);
    assert!(
        output.shapes[index + 1..]
            .iter()
            .any(|entry| matches!(entry.shape, Shape::Text(_)))
    );
}

#[test]
fn glass_lens_uses_a_bounded_mesh_and_warps_backdrop_coordinates() {
    let ctx = Context::default();
    let bounds = Rect::from_min_size(pos2(0.0, 0.0), vec2(256.0, 128.0));
    let rect = Rect::from_min_size(pos2(40.0, 24.0), vec2(170.0, 70.0));
    let texture = TextureId::User(1);
    for mode in [temivu::GlassMode::Frost, temivu::GlassMode::Prism] {
        let mut shapes = ctx.run_ui(Default::default(), |ui| {
            let painter = ui.painter();
            Glass::new(0.0).mode(mode).paint(
                painter,
                &Theme::light(),
                rect,
                Frame::new().fill(Color32::WHITE).corner_radius(28),
                Some(GlassBackdrop { texture, bounds }),
            );
        });
        shapes.textures_delta.clear();
        let lens = shapes
            .shapes
            .iter()
            .find_map(|entry| match &entry.shape {
                Shape::Mesh(mesh) if mesh.texture_id == texture => Some(mesh),
                _ => None,
            })
            .expect("the lens samples the supplied texture");
        assert!(lens.is_valid());
        assert_eq!(lens.vertices.len(), 144);
        assert!(lens.vertices.iter().all(|vertex| {
            rect.expand(0.001).contains(vertex.pos)
                && (0.0..=1.0).contains(&vertex.uv.x)
                && (0.0..=1.0).contains(&vertex.uv.y)
        }));
        let warped = lens.vertices.iter().any(|vertex| {
            let undistorted = (vertex.pos - bounds.min) / bounds.size();
            vertex.uv.distance(undistorted.to_pos2()) > 0.02
        });
        assert_eq!(warped, mode == temivu::GlassMode::Prism);
    }
}

#[test]
fn live_glass_adds_a_paint_callback_without_moving_the_dialog_content() {
    use egui_kittest::{Harness, kittest::Queryable};

    let mut harness = Harness::builder().build_ui_state(
        |ui, glass: &mut bool| {
            let theme = Theme::light();
            Glass::set_context(
                ui.ctx(),
                glass.then(|| Glass::default().mode(GlassMode::Frost)),
            );
            let mut open = true;
            Dialog::new(egui::Id::unique("glass-dialog"), "Glass dialog")
                .theme(&theme)
                .show(ui.ctx(), &mut open, |ui| ui.label("Stable content"));
        },
        false,
    );
    Glass::set_renderer(&harness.ctx, Some(Arc::new(TestRenderer)));
    harness.run();
    let original = harness.get_by_label("Stable content").rect();
    assert!(
        !harness
            .output()
            .shapes
            .iter()
            .any(|entry| region(&entry.shape).is_some())
    );

    *harness.state_mut() = true;
    harness.run();
    let backdrop = harness
        .output()
        .shapes
        .iter()
        .find_map(|entry| region(&entry.shape))
        .unwrap();
    assert_eq!(backdrop.mode, GlassMode::Frost);
    assert!(backdrop.rect.contains_rect(original));
    assert_eq!(harness.get_by_label("Stable content").rect(), original);
}

#[test]
fn glass_transition_starts_transparent_with_live_glass_then_tints() {
    let ctx = Context::default();
    let (theme, frame) = droplet_dialog_setup(&ctx);
    Glass::set_context(&ctx, Some(Glass::new(0.2)));
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let render =
        |time, open| render_droplet_dialog(&ctx, &theme, frame, "clear-entrance", time, open);

    assert_eq!(render(0.0, false), (None, None));
    // The opening frame is fully transparent: no opaque card flash and no
    // full-strength glass bubble before the surface has grown in.
    let (first_fill, first_backdrop) = render(0.01, true);
    assert!(
        first_backdrop.is_none_or(|strength| strength < 0.05),
        "the glass backdrop starts near zero, got {first_backdrop:?}"
    );
    assert!(
        first_fill.is_none_or(|alpha| alpha <= 8),
        "the first fill should be transparent, got {first_fill:?}"
    );
    let (early_fill, early_backdrop) = render(0.10, true);
    assert!(
        early_backdrop.is_none_or(|strength| strength < 0.05),
        "the glass lens should wait until the surface has grown, got {early_backdrop:?}"
    );
    let early = early_fill.expect("the fill is already ramping");
    assert!(
        (0..60).contains(&early),
        "early fill should stay mostly transparent, got {early}"
    );
    let (mid_fill, mid_backdrop) = render(0.20, true);
    let mid_strength = mid_backdrop.expect("the backdrop joins once the surface has grown");
    assert!(
        (0.05..0.95).contains(&mid_strength),
        "the backdrop should ramp in rather than jump to full strength, got {mid_strength}"
    );
    assert!(
        mid_fill.expect("mid fill") > early,
        "the fill should keep building while the backdrop joins"
    );

    // By the end the fill has ramped to the Prism material tint.
    let (settled, settled_backdrop) = render(1.0, true);
    assert!(
        (settled_backdrop.expect("settled backdrop") - 1.0).abs() < 0.001,
        "settled backdrop should be at full strength"
    );
    let settled = settled.expect("settled glass fill");
    assert!(
        (80..=120).contains(&settled),
        "settled fill should carry the Prism tint, got {settled}"
    );
    assert!(settled > early);

    // Closing fades the backdrop before the shell shrinks into a bubble, so a
    // small popup cannot leave a full-strength glass circle behind.
    render(1.01, false);
    let (closing_fill, closing_backdrop) = render(1.05, false);
    let closing_strength = closing_backdrop.expect("glass is still fading while closing");
    assert!(
        closing_strength > 0.0 && closing_strength < 1.0,
        "closing backdrop should fade with the fill, got {closing_strength}"
    );
    let closing = closing_fill.expect("closing fill");
    assert!(
        closing > 0 && closing < settled,
        "closing fill should be fading, got {closing}"
    );
    let (late_fill, late_backdrop) = render(1.10, false);
    assert!(
        late_backdrop.is_none(),
        "the glass lens lets go before the surface shrinks to a bubble, got {late_backdrop:?}"
    );
    assert!(
        late_fill.is_none_or(|alpha| alpha < closing),
        "late closing fill should keep fading, got {late_fill:?}"
    );
    assert_eq!(render(1.50, false), (None, None));

    // Removing the renderer restores the opaque fallback so content never
    // disappears.
    render(2.01, true);
    assert_eq!(render(3.0, true).1, Some(1.0));
    Glass::set_renderer(&ctx, None);
    assert_eq!(render(3.02, true), (Some(255), None));
}

#[test]
fn glass_transition_keeps_the_opaque_fallback_without_a_renderer() {
    let ctx = Context::default();
    let (theme, frame) = droplet_dialog_setup(&ctx);
    Glass::set_context(&ctx, Some(Glass::new(0.2)));
    let render =
        |time, open| render_droplet_dialog(&ctx, &theme, frame, "opaque-fallback", time, open);
    assert_eq!(render(0.0, false), (None, None));
    render(0.01, true);
    assert_eq!(render(0.10, true), (Some(255), None));
    assert_eq!(render(1.0, true), (Some(255), None));
}

#[test]
fn glass_presets_can_share_a_context_and_nest() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let frame = Frame::new().fill(Color32::WHITE).inner_margin(12);
    let mut output = ctx.run_ui(Default::default(), |ui| {
        Glass::frost().show(ui, &theme, frame, temivu::GlassProfile::Floating, |ui| {
            Glass::prism().show(ui, &theme, frame, temivu::GlassProfile::Floating, |ui| {
                ui.allocate_space(vec2(120.0, 40.0));
            });
        });
        Glass::soft_prism().show(ui, &theme, frame, temivu::GlassProfile::Dock, |ui| {
            ui.allocate_space(vec2(120.0, 40.0));
        });
        Glass::clear_frost().show(ui, &theme, frame, temivu::GlassProfile::Floating, |ui| {
            ui.allocate_space(vec2(120.0, 40.0));
        });
    });
    output.textures_delta.clear();
    let regions: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|entry| region(&entry.shape))
        .collect();
    assert_eq!(
        regions.iter().map(|region| region.mode).collect::<Vec<_>>(),
        [
            GlassMode::Frost,
            GlassMode::Prism,
            GlassMode::SoftPrism,
            GlassMode::Frost
        ]
    );
    assert!(regions[0].rect.contains_rect(regions[1].rect));
    let [frost, _, _, clear_frost] = regions.as_slice() else {
        panic!("all four presets should paint a glass region");
    };
    assert!(clear_frost.tint < frost.tint);
    assert!(clear_frost.tuning.blur < frost.tuning.blur);
    assert!(clear_frost.tuning.rim < frost.tuning.rim);
}
#[test]
fn glass_buttons_light_with_vesper_and_keep_press_strokes_off() {
    use egui_kittest::{Harness, kittest::Queryable};
    use temivu::{Button, ButtonVariant, Vesper};

    let theme = Theme::light();
    let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, clicks: &mut usize| {
            for (label, material) in [("Matte", Glass::frost()), ("Lens", Glass::prism())] {
                if Button::new(label, &theme)
                    .variant(ButtonVariant::Outline)
                    .glass(Some(material))
                    .show(ui)
                    .clicked()
                {
                    *clicks += 1;
                }
            }
        },
        0,
    );
    Glass::set_renderer(&harness.ctx, Some(Arc::new(TestRenderer)));
    harness.run_steps(3);
    assert_eq!(Glass::context(&harness.ctx), None);
    assert!(Vesper::context(&harness.ctx).is_none());
    let pose = harness.get_by_label("Lens").rect();
    let pos = pose.center();
    let primary = |pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: egui::Modifiers::NONE,
    };
    harness.event(egui::Event::PointerMoved(pos));
    harness.event(primary(true));
    harness.run_steps(6);

    fn inspect(shape: &Shape, bounds: Rect, lit: &mut bool) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| inspect(shape, bounds, lit)),
            Shape::Rect(shape) if bounds.intersects(shape.rect) => assert!(shape.stroke.is_empty()),
            Shape::Mesh(mesh)
                if mesh.vertices.iter().any(|v| {
                    bounds.contains(v.pos) && v.color.a() == 0 && v.color != Color32::TRANSPARENT
                }) =>
            {
                *lit = true
            }
            _ => (),
        }
    }
    let mut lit = false;
    for entry in &harness.output().shapes {
        inspect(&entry.shape, pose, &mut lit);
    }
    assert!(
        lit,
        "the held Glass button should paint Vesper into its background"
    );
    let callbacks: Vec<_> = harness
        .output()
        .shapes
        .iter()
        .filter_map(|entry| region(&entry.shape))
        .collect();
    let [frost, prism] = callbacks.as_slice() else {
        panic!("expected callbacks for all glass buttons");
    };
    assert_eq!(frost.mode, GlassMode::Frost);
    assert_eq!(prism.mode, GlassMode::Prism);
    let primitives = harness.ctx.tessellate(
        harness.output().shapes.clone(),
        harness.output().pixels_per_point,
    );
    assert!(primitives.iter().any(|entry| {
        let egui::epaint::Primitive::Callback(callback) = &entry.primitive else {
            return false;
        };
        callback.rect.center().distance(pos) < 1.0 && callback.rect.width() < pose.width()
    }));
    harness.event(primary(false));
    harness.run_steps(4);
    assert_eq!(*harness.state(), 1);
}

#[test]
fn opal_is_a_frosted_adaptive_live_material() {
    assert_eq!(Glass::opal(), Glass::new(0.2).mode(GlassMode::Opal));
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let rect = Rect::from_min_size(pos2(20.0, 20.0), vec2(200.0, 76.0));
    let frame = Frame::new().fill(Color32::WHITE).corner_radius(22);

    let opal = paint_glass(&ctx, &theme, Glass::opal(), rect, frame);
    let region = opal.region.expect("Opal uses the live renderer");
    assert_eq!(region.mode, GlassMode::Opal);
    assert_eq!(region.tint, 0.2);
    assert_eq!(region.tuning, GlassTuning::default());
    // The live Opal fill is only a faint theme glaze at default tint; the
    // shader carries the milky adaptive color, so dark content stays dark
    // even in a light theme.
    let alpha = opal.fill.a();
    assert!(
        (31..=46).contains(&alpha),
        "default Opal live glaze should be ~0.12-0.18 opaque, got alpha {alpha}"
    );

    let explicit = paint_glass(
        &ctx,
        &theme,
        Glass::new(0.35).mode(GlassMode::Opal),
        rect,
        frame,
    );
    let explicit_region = explicit.region.expect("explicit Opal mode");
    assert_eq!(explicit_region.mode, GlassMode::Opal);
    assert_eq!(explicit_region.tint, 0.35);
    assert!(
        explicit.fill.a() > opal.fill.a(),
        "higher Opal tint should build more frame fill: {} vs {}",
        explicit.fill.a(),
        opal.fill.a()
    );

    let zero_tint = paint_glass(
        &ctx,
        &theme,
        Glass::new(0.0).mode(GlassMode::Opal),
        rect,
        frame,
    );
    assert!(zero_tint.region.is_some(), "Opal stays live at zero tint");
    assert!(
        (10..=20).contains(&zero_tint.fill.a()),
        "zero-tint Opal should keep only a faint glaze, got alpha {}",
        zero_tint.fill.a()
    );
    assert!(zero_tint.fill.a() < opal.fill.a());

    let prism = paint_glass(&ctx, &theme, Glass::prism(), rect, frame);
    assert!(
        opal.fill.a() < prism.fill.a(),
        "Opal's implicit glaze should stay lighter than Prism's frame fill: {} vs {}",
        opal.fill.a(),
        prism.fill.a()
    );

    // Raising the tint slider builds the glaze toward a denser surface. At
    // this strength the pearl and navy fill colors are measurable.
    let light_strong = paint_glass(
        &ctx,
        &theme,
        Glass::new(0.8).mode(GlassMode::Opal),
        rect,
        frame,
    );
    let [light_r, light_g, light_b, light_a] = light_strong.fill.to_srgba_unmultiplied();
    assert!(
        (160..=200).contains(&light_a),
        "high-tint Opal glaze should build toward 0.7-0.8, got alpha {light_a}"
    );
    assert!(
        light_r >= 225 && light_g >= light_r && light_b >= light_g && light_b - light_r <= 20,
        "high-tint Opal fill should be cool pearl, got {:?}",
        light_strong.fill
    );

    let dark = paint_glass(
        &ctx,
        &Theme::dark(),
        Glass::new(0.8).mode(GlassMode::Opal),
        rect,
        Frame::new()
            .fill(Color32::from_rgb(23, 23, 23))
            .corner_radius(22),
    );
    let [dark_r, dark_g, dark_b, dark_a] = dark.fill.to_srgba_unmultiplied();
    assert!(
        (160..=200).contains(&dark_a),
        "high-tint dark Opal glaze should build toward 0.7-0.8, got alpha {dark_a}"
    );
    assert!(
        dark_r < 44 && dark_b > dark_g && dark_g > dark_r && dark_b >= dark_r + 24,
        "high-tint Opal fill on a dark theme should be navy, got {:?}",
        dark.fill
    );
}

#[test]
fn opal_fallback_is_cool_pearl_when_light_and_navy_when_dark() {
    let ctx = Context::default();
    let rect = Rect::from_min_size(pos2(24.0, 24.0), vec2(200.0, 80.0));
    let render = |theme: &Theme, card: Color32| {
        paint_glass(
            &ctx,
            theme,
            Glass::opal(),
            rect,
            Frame::new().fill(card).corner_radius(22),
        )
    };

    let light = render(&Theme::light(), Color32::WHITE);
    let dark = render(&Theme::dark(), Color32::from_rgb(23, 23, 23));
    assert!(light.region.is_none(), "the fallback has no live backdrop");
    assert!(dark.region.is_none(), "the fallback has no live backdrop");

    let [light_r, light_g, light_b, light_a] = light.fill.to_srgba_unmultiplied();
    let [dark_r, dark_g, dark_b, dark_a] = dark.fill.to_srgba_unmultiplied();
    assert!(light_a > 200, "light fallback stays opaque: {light_a}");
    assert!(dark_a > 200, "dark fallback stays opaque: {dark_a}");
    assert!(
        light_r >= 235 && light_g >= light_r && light_b >= light_g,
        "light fallback should be a cool near-white pearl, got {:?}",
        light.fill
    );
    assert!(
        light_b - light_r <= 16,
        "light fallback should not read as a purple/lavender tint, got {:?}",
        light.fill
    );
    assert!(
        dark_r < 48 && dark_b > dark_g && dark_g > dark_r && dark_b >= dark_r + 24,
        "dark fallback should be deep navy, got {:?}",
        dark.fill
    );
    let luma = |fill: Color32| {
        let [r, g, b, _] = fill.to_srgba_unmultiplied();
        0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)
    };
    assert!(luma(dark.fill) < luma(light.fill));
}

#[test]
fn dark_theme_lifts_glass_stroke_and_rim_contrast() {
    let ctx = Context::default();
    let rect = Rect::from_min_size(pos2(24.0, 24.0), vec2(220.0, 96.0));
    let frame = |theme: &Theme| {
        Frame::new()
            .fill(if theme.dark {
                Color32::from_rgb(23, 23, 23)
            } else {
                Color32::WHITE
            })
            .stroke(egui::Stroke::new(1.0, theme.border))
            .corner_radius(22)
    };
    let light_theme = Theme::light();
    let dark_theme = Theme::dark();
    let max_alpha = |vertices: &[egui::epaint::Vertex]| {
        vertices
            .iter()
            .map(|vertex| vertex.color.a())
            .max()
            .unwrap_or(0)
    };
    let right_edge_alpha = |vertices: &[egui::epaint::Vertex]| {
        vertices
            .iter()
            .filter(|vertex| {
                vertex.pos.x >= rect.right() - 2.0
                    && vertex.pos.y > rect.top() + 8.0
                    && vertex.pos.y < rect.bottom() - 8.0
            })
            .map(|vertex| vertex.color.a())
            .max()
            .unwrap_or(0)
    };

    // Fallback rim: the dark theme raises both the sheen and adds a fine
    // all-around hairline so the boundary reads against black.
    let light = paint_glass(
        &ctx,
        &light_theme,
        Glass::prism(),
        rect,
        frame(&light_theme),
    );
    let dark = paint_glass(&ctx, &dark_theme, Glass::prism(), rect, frame(&dark_theme));
    assert!(light.region.is_none() && dark.region.is_none());
    assert!(
        dark.stroke.color.a() >= 40 && dark.stroke.color.a() > light.stroke.color.a(),
        "dark stroke {} should exceed light stroke {}",
        dark.stroke.color.a(),
        light.stroke.color.a()
    );
    assert!(
        max_alpha(&dark.vertices) > max_alpha(&light.vertices),
        "dark rim sheen {} should exceed light sheen {}",
        max_alpha(&dark.vertices),
        max_alpha(&light.vertices)
    );
    assert!(max_alpha(&dark.vertices) >= 80);
    assert!(
        right_edge_alpha(&dark.vertices) >= 20,
        "dark rim should add a right-edge hairline, got {}",
        right_edge_alpha(&dark.vertices)
    );
    assert!(
        right_edge_alpha(&light.vertices) <= 4,
        "light rim should keep its directional sheen only"
    );

    // Live glass uses the frame stroke plus the optical rim. Dark lifts the
    // stroke above the light value and above the theme's own border.
    let live_ctx = Context::default();
    Glass::set_renderer(&live_ctx, Some(Arc::new(TestRenderer)));
    let light_live = paint_glass(
        &live_ctx,
        &light_theme,
        Glass::prism(),
        rect,
        frame(&light_theme),
    );
    let dark_live = paint_glass(
        &live_ctx,
        &dark_theme,
        Glass::prism(),
        rect,
        frame(&dark_theme),
    );
    assert!(light_live.region.is_some() && dark_live.region.is_some());
    assert_eq!(
        light_live.stroke.color.a(),
        7,
        "light Prism edge keeps its original value"
    );
    assert!(
        dark_live.stroke.color.a() >= 30
            && dark_live.stroke.color.a() > dark_theme.border.a()
            && dark_live.stroke.color.a() > light_live.stroke.color.a(),
        "dark live stroke {} should be readable above border {} and light {}",
        dark_live.stroke.color.a(),
        dark_theme.border.a(),
        light_live.stroke.color.a()
    );
    assert!(max_alpha(&dark_live.vertices) > max_alpha(&light_live.vertices));
}

#[test]
fn light_theme_edges_for_existing_materials_are_unchanged() {
    let rect = Rect::from_min_size(pos2(24.0, 24.0), vec2(200.0, 80.0));
    let theme = Theme::light();
    let frame = Frame::new()
        .fill(Color32::WHITE)
        .stroke(egui::Stroke::new(1.0, theme.border))
        .corner_radius(22);
    let cases = [
        ("Frost", Glass::frost(), 12u8, 12u8),
        ("Clear Frost", Glass::clear_frost(), 9, 9),
        ("Soft Prism", Glass::soft_prism(), 7, 12),
        ("Prism", Glass::prism(), 7, 15),
    ];
    for (name, glass, live_alpha, fallback_alpha) in cases {
        let ctx = Context::default();
        let fallback = paint_glass(&ctx, &theme, glass, rect, frame);
        assert_eq!(
            fallback.stroke.color.a(),
            fallback_alpha,
            "{name} fallback edge changed on the light theme"
        );
        assert!(fallback.region.is_none());

        let live_ctx = Context::default();
        Glass::set_renderer(&live_ctx, Some(Arc::new(TestRenderer)));
        let live = paint_glass(&live_ctx, &theme, glass, rect, frame);
        assert_eq!(
            live.stroke.color.a(),
            live_alpha,
            "{name} live edge changed on the light theme"
        );
        assert!(live.region.is_some());
    }
}
