use std::sync::Arc;

use egui::{Context, CornerRadius, Id, Rect, Shape, epaint::RectShape};
use egui_kittest::{Harness, kittest::Queryable};
use temivu::{Buoyant, Glass, GlassMode, GlassProfile, GlassRegion, GlassRenderer, Theme, Vesper};

struct TestRenderer;

impl GlassRenderer for TestRenderer {
    fn callback(&self, region: GlassRegion) -> egui::PaintCallback {
        egui::PaintCallback {
            rect: region.rect,
            callback: Arc::new(region),
        }
    }
}

fn glass_region(shape: &Shape) -> Option<&GlassRegion> {
    match shape {
        Shape::Callback(callback) => callback.callback.downcast_ref(),
        Shape::Vec(shapes) => shapes.iter().find_map(glass_region),
        _ => None,
    }
}

fn rects_of(shape: &Shape, out: &mut Vec<RectShape>) {
    match shape {
        Shape::Rect(rect) => out.push(rect.clone()),
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| rects_of(shape, out)),
        _ => {}
    }
}

fn rects(output: &egui::FullOutput) -> Vec<RectShape> {
    let mut rects = Vec::new();
    for entry in &output.shapes {
        rects_of(&entry.shape, &mut rects);
    }
    rects
}

fn text_position(output: &egui::FullOutput, needle: &str) -> Option<egui::Pos2> {
    output.shapes.iter().find_map(|entry| match &entry.shape {
        Shape::Text(text) if text.galley.job.text == needle => Some(text.pos),
        _ => None,
    })
}

fn has_mesh(shape: &Shape) -> bool {
    match shape {
        Shape::Mesh(_) => true,
        Shape::Vec(shapes) => shapes.iter().any(has_mesh),
        _ => false,
    }
}

fn lit(output: &egui::FullOutput) -> bool {
    output.shapes.iter().any(|entry| has_mesh(&entry.shape))
}

fn face_rect(output: &egui::FullOutput, theme: &Theme) -> Rect {
    rects(output)
        .into_iter()
        .find(|rect| rect.fill == theme.card && rect.stroke.color == theme.border)
        .map(|rect| rect.rect)
        .expect("buoyant surface face")
}

fn shadow_rect(output: &egui::FullOutput) -> RectShape {
    rects(output)
        .into_iter()
        .find(|rect| rect.blur_width > 0.0)
        .expect("buoyant surface shadow")
}

#[test]
fn solid_surface_paints_fill_outline_shadow_and_padding() {
    let ctx = Context::default();
    let theme = Theme::dark();
    assert_eq!(Glass::context(&ctx), None);
    let mut bounds = Rect::NOTHING;
    let mut output = ctx.run_ui(Default::default(), |ui| {
        let response = Buoyant::new(Id::unique("buoyant-surface"), &theme)
            .radius(18.0)
            .padding(14.0)
            .show(ui, |ui| ui.label("Floating content"));
        bounds = response.response.rect;
    });
    output.textures_delta.clear();
    assert!(
        !output
            .shapes
            .iter()
            .any(|entry| glass_region(&entry.shape).is_some())
    );
    let shapes = rects(&output);
    let face = shapes
        .iter()
        .find(|rect| rect.fill == theme.card && rect.stroke.color == theme.border)
        .expect("solid elevated surface");
    assert_eq!(face.rect, bounds);
    assert_eq!(face.corner_radius, CornerRadius::same(18));
    assert_eq!(face.stroke.width, 1.0);
    assert_eq!(face.blur_width, 0.0);

    let shadow = shapes
        .iter()
        .find(|rect| rect.blur_width > 0.0)
        .expect("soft shadow");
    assert!(shadow.fill.a() > 0, "the shadow is visible");
    assert!(shadow.blur_width >= 20.0, "the shadow is soft");
    assert!(
        shadow.rect.min.y > face.rect.min.y,
        "the shadow falls below"
    );
    assert_eq!(shadow.rect.width(), face.rect.width());

    let content = text_position(&output, "Floating content").expect("content label");
    assert!(content.x >= face.rect.left() + 14.0);
    assert!(content.y >= face.rect.top() + 14.0);
    assert!(face.rect.contains(content));
}

#[test]
fn pill_and_no_shadow_options_shape_the_surface() {
    let ctx = Context::default();
    let theme = Theme::light();
    let mut bounds = Rect::NOTHING;
    let mut output = ctx.run_ui(Default::default(), |ui| {
        let response = Buoyant::new(Id::unique("buoyant-pill"), &theme)
            .pill()
            .shadow(None)
            .show(ui, |ui| ui.label("Pill"));
        bounds = response.response.rect;
    });
    output.textures_delta.clear();
    let shapes = rects(&output);
    let face = shapes
        .iter()
        .find(|rect| rect.fill == theme.card && rect.stroke.color == theme.border)
        .expect("pill surface");
    assert_eq!(face.rect, bounds);
    assert_eq!(face.corner_radius, CornerRadius::same(255));
    assert!(
        !shapes.iter().any(|rect| rect.blur_width > 0.0),
        "shadow(None) removes the shadow"
    );
}

#[test]
fn live_glass_callback_wraps_content_with_the_requested_material() {
    let ctx = Context::default();
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let theme = Theme::light();
    let mut bounds = Rect::NOTHING;
    let mut output = ctx.run_ui(Default::default(), |ui| {
        let response = Buoyant::new(Id::unique("buoyant-glass"), &theme)
            .glass(Some(Glass::prism()))
            .glass_profile(GlassProfile::Dock)
            .lighting(None)
            .radius(26.0)
            .show(ui, |ui| ui.label("Through the lens"));
        bounds = response.response.rect;
    });
    output.textures_delta.clear();
    let (callback_index, region) = output
        .shapes
        .iter()
        .enumerate()
        .find_map(|(index, entry)| glass_region(&entry.shape).map(|region| (index, region)))
        .expect("live glass callback");
    assert_eq!(region.mode, GlassMode::Prism);
    assert_eq!(region.profile, GlassProfile::Dock);
    assert_eq!(region.corners.nw, 26.0);
    assert_eq!(region.rect, bounds);
    assert!(
        output.shapes[callback_index + 1..]
            .iter()
            .any(|entry| matches!(
                &entry.shape,
                Shape::Text(text) if text.galley.job.text == "Through the lens"
            )),
        "content draws above the glass backdrop"
    );
    assert!(
        rects(&output).iter().any(|rect| rect.blur_width > 0.0),
        "live glass keeps the floating shadow"
    );
}

#[test]
fn ambient_glass_follows_the_context_and_falls_back_without_a_renderer() {
    let ctx = Context::default();
    let theme = Theme::light();
    Glass::set_context(&ctx, Some(Glass::soft_prism()));

    // The context asks for glass but no renderer is installed: the surface
    // must stay opaque enough to read, with no glass callback.
    let mut bounds = Rect::NOTHING;
    let mut output = ctx.run_ui(Default::default(), |ui| {
        let response = Buoyant::new(Id::unique("buoyant-ambient"), &theme)
            .lighting(None)
            .show(ui, |ui| ui.label("Ambient"));
        bounds = response.response.rect;
    });
    output.textures_delta.clear();
    assert!(
        !output
            .shapes
            .iter()
            .any(|entry| glass_region(&entry.shape).is_some())
    );
    let shapes = rects(&output);
    let face = shapes
        .iter()
        .find(|rect| rect.blur_width == 0.0 && rect.rect == bounds)
        .expect("solid fallback face");
    assert!(
        face.fill.a() >= 200,
        "fallback surface stays legible: {:?}",
        face.fill
    );
    assert!(shapes.iter().any(|rect| rect.blur_width > 0.0));

    // Installing a renderer activates the inherited context material.
    Glass::set_renderer(&ctx, Some(Arc::new(TestRenderer)));
    let mut output = ctx.run_ui(Default::default(), |ui| {
        Buoyant::new(Id::unique("buoyant-ambient"), &theme)
            .lighting(None)
            .show(ui, |ui| ui.label("Ambient"));
    });
    output.textures_delta.clear();
    let region = output
        .shapes
        .iter()
        .find_map(|entry| glass_region(&entry.shape))
        .expect("inherited context glass");
    assert_eq!(region.mode, GlassMode::SoftPrism);
    assert_eq!(region.profile, GlassProfile::Floating);

    // Explicit None opts out even when the context and renderer provide glass.
    let mut output = ctx.run_ui(Default::default(), |ui| {
        Buoyant::new(Id::unique("buoyant-solid"), &theme)
            .glass(None)
            .lighting(None)
            .show(ui, |ui| ui.label("Solid"));
    });
    output.textures_delta.clear();
    assert!(
        !output
            .shapes
            .iter()
            .any(|entry| glass_region(&entry.shape).is_some())
    );
    assert!(
        rects(&output)
            .iter()
            .any(|rect| rect.fill == theme.card && rect.blur_width == 0.0)
    );
}

#[test]
fn hover_and_press_lift_the_surface_and_deepen_its_shadow() {
    let theme = Theme::dark();
    let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, _: &mut usize| {
            Buoyant::new(Id::unique("buoyant-lift"), &theme).show(ui, |ui| ui.label("Lift me"));
        },
        0,
    );
    harness
        .ctx
        .all_styles_mut(|style| style.animation_time = 0.2);
    harness.run_steps(3);
    let rest = face_rect(harness.output(), &theme);
    let rest_shadow = shadow_rect(harness.output());

    harness.hover_at(rest.center());
    harness.run_steps(60);
    let hovered = face_rect(harness.output(), &theme);
    let hover_shadow = shadow_rect(harness.output());
    assert!(
        hovered.min.y < rest.min.y - 0.25,
        "hover raises the surface: rest {rest:?}, hovered {hovered:?}"
    );
    assert!(
        hovered.width() > rest.width() + 0.1,
        "hover scales the surface up: rest {rest:?}, hovered {hovered:?}"
    );
    assert!(
        hover_shadow.blur_width > rest_shadow.blur_width,
        "hover softens and deepens the shadow"
    );
    assert!(hover_shadow.fill.a() > rest_shadow.fill.a());
    assert!(hover_shadow.rect.min.y > rest_shadow.rect.min.y);

    harness.drag_at(rest.center());
    harness.run_steps(60);
    let pressed = face_rect(harness.output(), &theme);
    let pressed_shadow = shadow_rect(harness.output());
    assert!(
        pressed.min.y < hovered.min.y - 0.25,
        "press raises the surface further: hovered {hovered:?}, pressed {pressed:?}"
    );
    assert!(
        pressed.width() < hovered.width() - 0.1,
        "press compresses the surface: hovered {hovered:?}, pressed {pressed:?}"
    );
    assert!(pressed_shadow.fill.a() > hover_shadow.fill.a());

    harness.drop_at(rest.center());
    harness.run_steps(90);
    let settled = face_rect(harness.output(), &theme);
    let settled_shadow = shadow_rect(harness.output());
    assert!(
        (settled.min.y - rest.min.y).abs() < 0.2,
        "release settles back to rest: rest {rest:?}, settled {settled:?}"
    );
    assert_eq!(settled_shadow.blur_width, rest_shadow.blur_width);
}

#[test]
fn zero_lift_keeps_the_elevated_surface_still() {
    let theme = Theme::dark();
    let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, _: &mut usize| {
            Buoyant::new(Id::unique("buoyant-grounded"), &theme)
                .lift(0.0)
                .show(ui, |ui| ui.label("Grounded"));
        },
        0,
    );
    harness
        .ctx
        .all_styles_mut(|style| style.animation_time = 0.2);
    harness.run_steps(3);
    let rest = face_rect(harness.output(), &theme);
    let rest_shadow = shadow_rect(harness.output());

    harness.hover_at(rest.center());
    harness.run_steps(30);
    assert_eq!(
        face_rect(harness.output(), &theme),
        rest,
        "lift(0.0) keeps the surface still on hover"
    );
    assert_eq!(
        shadow_rect(harness.output()).blur_width,
        rest_shadow.blur_width
    );

    harness.drag_at(rest.center());
    harness.run_steps(30);
    assert_eq!(
        face_rect(harness.output(), &theme),
        rest,
        "lift(0.0) keeps the surface still on press"
    );
    harness.drop_at(rest.center());
    harness.run_steps(5);
}

#[test]
fn reduced_motion_disables_the_lift_and_shadow_change() {
    let mut expected = Theme::dark();
    expected.motion.reduced_motion = true;
    let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, _: &mut usize| {
            let mut theme = Theme::dark();
            theme.motion.reduced_motion = true;
            Buoyant::new(Id::unique("buoyant-reduced"), &theme)
                .lift(4.0)
                .show(ui, |ui| ui.label("Still"));
        },
        0,
    );
    harness
        .ctx
        .all_styles_mut(|style| style.animation_time = 0.2);
    harness.run_steps(3);
    let rest = face_rect(harness.output(), &expected);
    let rest_shadow = shadow_rect(harness.output());

    harness.hover_at(rest.center());
    harness.run_steps(20);
    assert_eq!(
        face_rect(harness.output(), &expected),
        rest,
        "hover must not move or scale the surface under reduced motion"
    );
    let shadow = shadow_rect(harness.output());
    assert_eq!(shadow.blur_width, rest_shadow.blur_width);
    assert_eq!(shadow.fill, rest_shadow.fill);

    harness.drag_at(rest.center());
    harness.run_steps(20);
    assert_eq!(
        face_rect(harness.output(), &expected),
        rest,
        "press must not move or scale the surface under reduced motion"
    );
    harness.drop_at(rest.center());
    harness.run_steps(5);
}

#[test]
fn child_controls_keep_their_clicks_while_the_surface_lifts() {
    let theme = Theme::dark();
    let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, clicks: &mut usize| {
            let response = Buoyant::new(Id::unique("buoyant-child"), &theme)
                .lift(3.0)
                .show(ui, |ui| ui.button("Child action"));
            assert!(
                !response.response.clicked(),
                "the surface frame must not claim the child's click"
            );
            if response.inner.clicked() {
                *clicks += 1;
            }
        },
        0,
    );
    harness
        .ctx
        .all_styles_mut(|style| style.animation_time = 0.2);
    harness.run_steps(3);
    let rest = face_rect(harness.output(), &theme);
    let center = harness.get_by_label("Child action").rect().center();
    harness.hover_at(center);
    harness.run_steps(30);
    let lifted = face_rect(harness.output(), &theme);
    assert!(lifted.min.y < rest.min.y - 0.25, "the surface is lifted");

    harness.get_by_label("Child action").click();
    harness.run_steps(8);
    assert_eq!(*harness.state(), 1, "the child button receives the click");
}

#[test]
fn vesper_light_follows_the_surface_and_can_be_disabled() {
    let theme = Theme::dark();
    let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, lit: &mut bool| {
            Buoyant::new(Id::unique("buoyant-light"), &theme)
                .lighting((*lit).then(Vesper::subtle))
                .show(ui, |ui| ui.label("Lit"));
        },
        true,
    );
    harness
        .ctx
        .all_styles_mut(|style| style.animation_time = 0.2);
    harness.run_steps(3);
    let center = face_rect(harness.output(), &theme).center();
    harness.hover_at(center);
    harness.run_steps(30);
    assert!(
        lit(harness.output()),
        "Vesper paints interaction light on the hovered surface"
    );

    *harness.state_mut() = false;
    harness.run_steps(6);
    assert!(
        !lit(harness.output()),
        "lighting(None) leaves the hovered surface unlit"
    );
}
