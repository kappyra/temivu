use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use temivu::Dialog;

#[test]
fn escape_closes_open_dialog_and_closed_dialog_is_absent() {
    let mut harness = Harness::builder().build_ui_state(
        |ui, open: &mut bool| {
            Dialog::new(egui::Id::unique("example-dialog"), "Example").show(ui.ctx(), open, |ui| {
                ui.label("Dialog content");
            });
        },
        true,
    );
    harness.run();
    harness.get_by_label("Dialog content");
    assert!(
        harness
            .get_by_role_and_label(egui::accesskit::Role::Dialog, "Example")
            .accesskit_node()
            .is_modal()
    );
    harness.key_press(egui::Key::Escape);
    harness.run();
    assert!(!*harness.state());
    harness.run();
    assert!(harness.query_by_label("Dialog content").is_none());
}

#[test]
fn backdrop_blocks_background_and_respects_dismiss_policy() {
    for dismissible in [true, false] {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(500.0, 300.0))
            .build_ui_state(
                move |ui, state: &mut (bool, bool)| {
                    if ui.button("Background action").clicked() {
                        state.1 = true;
                    }
                    Dialog::new(egui::Id::unique("backdrop-dialog"), "Example")
                        .barrier_dismissible(dismissible)
                        .show(ui.ctx(), &mut state.0, |ui| {
                            ui.label("Modal content");
                        });
                },
                (true, false),
            );
        harness.run();
        harness.get_by_label("Background action").click();
        harness.run();
        assert!(!harness.state().1, "background received a modal click");
        assert_eq!(harness.state().0, !dismissible);
    }
}

#[test]
fn keyboard_navigation_stays_in_modal_while_open() {
    let mut harness = Harness::builder().build_ui(|ui| {
        let _ = ui.button("Background");
        let mut open = true;
        Dialog::new(egui::Id::unique("focus-dialog"), "Example").show(ui.ctx(), &mut open, |ui| {
            let _ = ui.button("Dialog action");
        });
    });
    harness.run();
    let mut reached_action = false;
    for _ in 0..3 {
        harness.key_press(egui::Key::Tab);
        harness.run();
        assert!(
            !harness
                .get_by_label("Background")
                .accesskit_node()
                .is_focused()
        );
        reached_action |= harness
            .get_by_label("Dialog action")
            .accesskit_node()
            .is_focused();
    }
    assert!(reached_action);
}

#[test]
fn dismissal_restores_focus_to_the_trigger() {
    let mut harness = Harness::builder().build_ui_state(
        |ui, open: &mut bool| {
            if ui.button("Open dialog").clicked() {
                *open = true;
            }
            Dialog::new(egui::Id::unique("restore-focus"), "Example").show(ui.ctx(), open, |ui| {
                let _ = ui.button("Dialog action");
            });
        },
        false,
    );
    harness.get_by_label("Open dialog").focus();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(*harness.state());
    assert!(
        harness
            .get_by_role_and_label(egui::accesskit::Role::Dialog, "Example")
            .accesskit_node()
            .is_focused()
    );
    harness.key_press(egui::Key::Tab);
    harness.run();
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(!*harness.state());
    assert!(
        harness
            .get_by_label("Open dialog")
            .accesskit_node()
            .is_focused()
    );
}

#[test]
fn themed_dialog_draws_card_border_rounded_corners_and_barrier() {
    use temivu::Theme;
    let theme = Theme::light();
    let barrier = theme.barrier;
    let card = theme.card;
    let border = theme.border;
    let mut harness = Harness::builder().build_ui_state(
        |ui, open: &mut bool| {
            Dialog::new(egui::Id::unique("themed-dialog"), "Example")
                .theme(&theme)
                .show(ui.ctx(), open, |ui| {
                    ui.label("Themed content");
                });
        },
        true,
    );
    harness.run();
    harness.get_by_label("Themed content");
    let shapes = &harness.output().shapes;
    assert!(
        shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect) if rect.fill == barrier
        )),
        "the themed dialog uses the theme barrier color"
    );
    assert!(
        shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect)
                if rect.fill == card
                    && rect.stroke.color == border
                    && rect.stroke.width == 1.0
                    && rect.corner_radius.nw == 20
        )),
        "the themed dialog uses the card, border and rounded corners"
    );
}

#[test]
fn anchored_droplet_dialog_morphs_and_its_exit_does_not_run_content() {
    fn has_mesh(shape: &egui::Shape) -> bool {
        match shape {
            egui::Shape::Mesh(_) => true,
            egui::Shape::Vec(shapes) => shapes.iter().any(has_mesh),
            _ => false,
        }
    }
    let ctx = egui::Context::default();
    let theme = temivu::Theme::light();
    theme.apply(&ctx);
    let mut calls = 0;
    for (time, state) in [(0.0, false), (0.04, true), (0.12, true), (0.2, false)] {
        let previous_calls = calls;
        let mut open = state;
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| {
                Dialog::new(egui::Id::unique("droplet-modal"), "Example")
                    .theme(&theme)
                    .liquid(temivu::liquid::LiquidStyle::droplet())
                    .source(egui::Rect::from_min_size(
                        egui::pos2(278.0, 210.0),
                        egui::vec2(44.0, 44.0),
                    ))
                    .show(ui.ctx(), &mut open, |ui| {
                        calls += 1;
                        ui.label("Content");
                    });
            },
        );
        if time == 0.12 {
            assert!(
                output.shapes.iter().any(|entry| has_mesh(&entry.shape)),
                "the modal frame should use Droplet geometry"
            );
        }
        if !state {
            assert_eq!(calls, previous_calls);
        }
        output.textures_delta.clear();
    }
}

#[test]
fn modal_frame_and_input_stay_in_sync_with_custom_area() {
    let theme = temivu::Theme::light();
    let card = theme.card;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(390.0, 640.0))
        .build_ui_state(
            move |ui, open| {
                let ctx = ui.ctx();
                let area = egui::Modal::default_area(egui::Id::unique("physical-modal-area"));
                Dialog::new(egui::Id::unique("logical-modal"), "Example")
                    .theme(&theme)
                    .area(area)
                    .liquid(temivu::liquid::LiquidStyle::bloom())
                    .source(egui::Rect::from_min_size(
                        egui::pos2(20.0, 52.0),
                        egui::vec2(110.0, 44.0),
                    ))
                    .show(ctx, open, |ui| {
                        ui.set_width(250.0);
                        let _ = ui.button("Apply changes");
                    });
            },
            false,
        );
    harness
        .ctx
        .all_styles_mut(|style| style.animation_time = 0.2);
    *harness.state_mut() = true;
    for time in [1.0, 1.08] {
        harness.input_mut().time = Some(time);
        harness.step();
    }
    let moving_frame = harness
        .output()
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.fill == card && rect.corner_radius.nw >= 20 => {
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("visible moving card");
    assert!(moving_frame.width() < 250.0);
    assert!(
        harness
            .get_by_label("Apply changes")
            .accesskit_node()
            .is_disabled()
    );

    harness.input_mut().time = Some(1.6);
    harness.step();
    assert!(
        !harness
            .get_by_label("Apply changes")
            .accesskit_node()
            .is_disabled()
    );
    let settled = harness
        .get_by_role_and_label(egui::accesskit::Role::Dialog, "Example")
        .rect();
    assert!(settled.width() > 250.0 && settled.right() < 390.0);

    *harness.state_mut() = false;
    harness.input_mut().time = Some(1.62);
    harness.step();
    assert!(harness.query_by_label("Apply changes").is_none());
    assert!(
        harness
            .output()
            .shapes
            .iter()
            .any(|shape| { matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == card) }),
        "the outgoing card should still be visible"
    );
}

#[test]
fn centered_droplet_dialog_starts_as_a_small_surface() {
    let ctx = egui::Context::default();
    let theme = temivu::Theme::light();
    theme.apply(&ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.2);
    let fill = egui::Color32::from_rgb(212, 227, 241);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(720.0, 500.0));
    let render_width = |time, mut open| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                Dialog::new(egui::Id::unique("center-expansion"), "Example")
                    .theme(&theme)
                    .liquid(temivu::liquid::LiquidStyle::droplet())
                    .frame(egui::Frame::new().fill(fill).corner_radius(24))
                    .show(ui.ctx(), &mut open, |ui| {
                        ui.set_width(360.0);
                        ui.label("Confirmation");
                    });
            },
        );
        let width = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect.width()),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| match shape {
                egui::Shape::Path(path) if path.fill == fill => {
                    Some(egui::Rect::from_points(&path.points).width())
                }
                _ => None,
            }),
            _ => None,
        });
        output.textures_delta.clear();
        width
    };
    render_width(0.0, false);
    render_width(0.05, true);
    let early = render_width(0.14, true).expect("opening surface");
    let settled = render_width(0.8, true).expect("settled surface");
    assert!(early < settled * 0.7, "early={early}, settled={settled}");
}

#[test]
fn overlapping_droplet_dialog_matches_the_trigger_in_both_directions() {
    use egui::{Color32, Frame, Rect, Shape, pos2, vec2};

    let ctx = egui::Context::default();
    let theme = temivu::Theme::light();
    theme.apply(&ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.2);
    let fill = Color32::from_rgb(192, 214, 221);
    let render = |time, mut open| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(480.0, 420.0))),
                ..Default::default()
            },
            |ui| {
                Dialog::new(egui::Id::unique("overlapping-source"), "Example")
                    .theme(&theme)
                    .liquid(temivu::liquid::LiquidStyle::droplet())
                    .source(Rect::from_center_size(pos2(230.0, 210.0), vec2(44.0, 44.0)))
                    .frame(Frame::new().fill(fill).inner_margin(16).corner_radius(24))
                    .show(ui.ctx(), &mut open, |ui| {
                        ui.set_width(160.0);
                        ui.button("Apply")
                    });
            },
        );
        output.textures_delta.clear();
        output
    };
    let width = |output: &egui::FullOutput| {
        output.shapes.iter().find_map(|entry| match &entry.shape {
            Shape::Vec(shapes) => shapes.iter().find_map(|shape| match shape {
                Shape::Path(path) if path.fill == fill => {
                    Some(Rect::from_points(&path.points).width())
                }
                _ => None,
            }),
            _ => None,
        })
    };
    render(0.0, false);
    render(0.01, true);
    let expanding = width(&render(0.10, true)).expect("matched Droplet outline");
    assert!((44.0..192.0).contains(&expanding));
    render(1.0, true);
    render(1.01, false);
    let retracting = width(&render(1.10, false)).expect("matched closing outline");
    assert!((44.0..192.0).contains(&retracting));
}

const PEARL_FILL: egui::Color32 = egui::Color32::from_rgb(214, 228, 242);
const DIAGNOSTIC_FILL: egui::Color32 = egui::Color32::from_rgb(204, 222, 218);

// The fade multiplies every channel, so intermediate frames do not have the
// settled fill bytes. Identify the card by geometry instead: it is the only
// filled surface narrower than the screen (the modal barrier spans it).
fn card_rect(shape: &egui::Shape, screen: egui::Rect) -> Option<egui::Rect> {
    match shape {
        egui::Shape::Rect(rect)
            if rect.fill.a() > 0 && rect.rect.width() < screen.width() - 1.0 =>
        {
            Some(rect.rect)
        }
        egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| card_rect(shape, screen)),
        _ => None,
    }
}

fn path_rect(shape: &egui::Shape) -> Option<egui::Rect> {
    match shape {
        egui::Shape::Path(path) if path.fill.a() > 0 => Some(egui::Rect::from_points(&path.points)),
        egui::Shape::Vec(shapes) => shapes.iter().find_map(path_rect),
        _ => None,
    }
}

fn output_card_width(output: &egui::FullOutput, screen: egui::Rect) -> Option<f32> {
    output
        .shapes
        .iter()
        .find_map(|entry| card_rect(&entry.shape, screen).map(|rect| rect.width()))
}

fn output_card_kind(output: &egui::FullOutput, screen: egui::Rect) -> Option<&'static str> {
    output.shapes.iter().find_map(|entry| {
        if card_rect(&entry.shape, screen).is_some() {
            Some("rect")
        } else if path_rect(&entry.shape).is_some() {
            Some("path")
        } else {
            None
        }
    })
}

fn output_has_fill_path(output: &egui::FullOutput) -> bool {
    output
        .shapes
        .iter()
        .any(|entry| path_rect(&entry.shape).is_some())
}

fn text_size(shape: &egui::Shape, text: &str) -> Option<egui::Vec2> {
    match shape {
        egui::Shape::Text(label) if label.galley.text() == text => Some(label.galley.size()),
        egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| text_size(shape, text)),
        _ => None,
    }
}

fn output_text_size(output: &egui::FullOutput, text: &str) -> Option<egui::Vec2> {
    output
        .shapes
        .iter()
        .find_map(|entry| text_size(&entry.shape, text))
}

/// Render an early frame of a centered dialog, optionally with a source,
/// an explicit `.liquid(...)` or an explicit context default.
fn early_dialog(
    id: &'static str,
    motion: Option<temivu::liquid::LiquidStyle>,
    source: Option<egui::Rect>,
    context_default: Option<temivu::liquid::LiquidStyle>,
) -> egui::FullOutput {
    let ctx = egui::Context::default();
    let theme = temivu::Theme::light();
    theme.apply(&ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.2);
    if let Some(default) = context_default {
        default.set_context_default(&ctx);
    }
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0));
    let render = |time, mut open: bool| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                let mut dialog = Dialog::new(egui::Id::unique(id), "Example")
                    .theme(&theme)
                    .frame(
                        egui::Frame::new()
                            .fill(DIAGNOSTIC_FILL)
                            .inner_margin(16)
                            .corner_radius(24),
                    );
                if let Some(source) = source {
                    dialog = dialog.source(source);
                }
                if let Some(motion) = motion {
                    dialog = dialog.liquid(motion);
                }
                dialog.show(ui.ctx(), &mut open, |ui| {
                    ui.set_width(200.0);
                    ui.label("Example content");
                });
            },
        );
        output.textures_delta.clear();
        output
    };
    render(0.0, false);
    render(0.05, true);
    render(0.14, true)
}

#[test]
fn centered_dialog_defaults_to_pearl_and_scales_its_content() {
    let ctx = egui::Context::default();
    let theme = temivu::Theme::light();
    theme.apply(&ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.2);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(720.0, 500.0));
    let render = |time, mut open: bool| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                Dialog::new(egui::Id::unique("pearl-default"), "Example")
                    .theme(&theme)
                    .frame(
                        egui::Frame::new()
                            .fill(PEARL_FILL)
                            .corner_radius(24)
                            .inner_margin(16),
                    )
                    .show(ui.ctx(), &mut open, |ui| {
                        ui.set_width(320.0);
                        ui.label("Pearl content");
                    });
            },
        );
        output.textures_delta.clear();
        output
    };
    render(0.0, false);
    render(0.05, true);
    let early = render(0.14, true);
    let settled = render(1.0, true);
    let early_width = output_card_width(&early, screen).expect("early Pearl card");
    let settled_width = output_card_width(&settled, screen).expect("settled Pearl card");
    assert!(
        early_width < settled_width * 0.8,
        "early={early_width}, settled={settled_width}"
    );
    assert!(early_width > settled_width * 0.35);
    assert!(
        !output_has_fill_path(&early),
        "a centered dialog must not use the matched Droplet outline"
    );
    let early_text = output_text_size(&early, "Pearl content").expect("early scaled label");
    let settled_text = output_text_size(&settled, "Pearl content").expect("settled label");
    assert!(
        early_text.x < settled_text.x * 0.8,
        "early={early_text:?}, settled={settled_text:?}"
    );
    // Pearl attaches the content to the surface: both shrink by the same
    // uniform spring scale rather than keeping full-size text (Bloom) or a
    // restrained 0.80+ reveal (Droplet).
    let card_ratio = early_width / settled_width;
    let text_ratio = early_text.x / settled_text.x;
    assert!(
        (card_ratio - text_ratio).abs() < 0.04,
        "card ratio={card_ratio}, text ratio={text_ratio}"
    );
}

#[test]
fn centered_dialog_motion_respects_source_overrides_and_context_defaults() {
    use egui::{Rect, pos2, vec2};
    use temivu::liquid::LiquidStyle;

    let source = Rect::from_center_size(pos2(320.0, 236.0), vec2(44.0, 44.0));
    let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(640.0, 480.0));
    let kind = |output: &egui::FullOutput| output_card_kind(output, screen);
    let centered = early_dialog("centered-default", None, None, None);
    assert_eq!(
        kind(&centered),
        Some("rect"),
        "a centered dialog without configuration reveals with Pearl"
    );
    let anchored = early_dialog("source-default", None, Some(source), None);
    assert_eq!(
        kind(&anchored),
        Some("path"),
        "a source-anchored dialog keeps the Droplet connection"
    );
    let centered_text = output_text_size(&centered, "Example content").expect("Pearl label");
    let settled_text = {
        // The same content settled gives the reference text size.
        let ctx = egui::Context::default();
        let theme = temivu::Theme::light();
        theme.apply(&ctx);
        ctx.all_styles_mut(|style| style.animation_time = 0.2);
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(640.0, 480.0));
        let render = |time, mut open: bool| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    time: Some(time),
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| {
                    Dialog::new(egui::Id::unique("centered-settled"), "Example")
                        .theme(&theme)
                        .frame(
                            egui::Frame::new()
                                .fill(DIAGNOSTIC_FILL)
                                .inner_margin(16)
                                .corner_radius(24),
                        )
                        .show(ui.ctx(), &mut open, |ui| {
                            ui.set_width(200.0);
                            ui.label("Example content");
                        });
                },
            );
            output.textures_delta.clear();
            output
        };
        render(0.0, false);
        render(0.05, true);
        render(1.0, true)
    };
    let settled_text = output_text_size(&settled_text, "Example content").expect("settled label");
    assert!(
        centered_text.x < settled_text.x * 0.8,
        "Pearl scales the content with the surface"
    );
    let anchored_pearl = early_dialog(
        "source-pearl",
        Some(LiquidStyle::pearl()),
        Some(source),
        None,
    );
    assert_eq!(
        kind(&anchored_pearl),
        Some("rect"),
        "explicit Pearl overrides the source connection"
    );
    let centered_droplet =
        early_dialog("centered-droplet", Some(LiquidStyle::droplet()), None, None);
    assert_eq!(
        kind(&centered_droplet),
        Some("path"),
        "explicit Droplet overrides the centered Pearl default"
    );
    let context_droplet = early_dialog("context-droplet", None, None, Some(LiquidStyle::droplet()));
    assert_eq!(
        kind(&context_droplet),
        Some("path"),
        "an explicit context default still overrides the Pearl default"
    );
}

#[test]
fn pearl_dialog_closes_with_a_scaled_fading_snapshot() {
    let ctx = egui::Context::default();
    let theme = temivu::Theme::light();
    theme.apply(&ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.2);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(720.0, 500.0));
    let calls = std::cell::Cell::new(0usize);
    let render = |time, mut open: bool| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                Dialog::new(egui::Id::unique("pearl-close"), "Example")
                    .theme(&theme)
                    .frame(
                        egui::Frame::new()
                            .fill(PEARL_FILL)
                            .corner_radius(24)
                            .inner_margin(16),
                    )
                    .show(ui.ctx(), &mut open, |ui| {
                        calls.set(calls.get() + 1);
                        ui.set_width(320.0);
                        ui.label("Pearl content");
                    });
            },
        );
        output.textures_delta.clear();
        output
    };
    render(0.0, false);
    render(0.05, true);
    let settled = render(1.0, true);
    let settled_width = output_card_width(&settled, screen).expect("settled Pearl card");
    let settled_text = output_text_size(&settled, "Pearl content").expect("settled label");
    let opened_calls = calls.get();
    assert!(opened_calls > 0);

    render(1.02, false);
    let closing = render(1.12, false);
    assert_eq!(
        calls.get(),
        opened_calls,
        "the Pearl exit replays the snapshot instead of running content"
    );
    let closing_width = output_card_width(&closing, screen).expect("outgoing Pearl card");
    assert!(
        closing_width < settled_width * 0.86,
        "closing={closing_width}, settled={settled_width}"
    );
    assert!(
        closing_width > settled_width * 0.25,
        "the outgoing card is still visible while it shrinks"
    );
    let closing_text = output_text_size(&closing, "Pearl content").expect("outgoing label");
    assert!(
        closing_text.x < settled_text.x * 0.9,
        "the outgoing content scales down with the surface"
    );
    let gone = render(2.0, false);
    assert!(
        output_card_width(&gone, screen).is_none(),
        "the Pearl card is removed after the close settles"
    );
    assert!(output_text_size(&gone, "Pearl content").is_none());
}

#[test]
fn pearl_dialog_reduced_motion_settles_immediately() {
    let ctx = egui::Context::default();
    let mut theme = temivu::Theme::light();
    theme.motion.reduced_motion = true;
    theme.apply(&ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.2);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(720.0, 500.0));
    let render = |time, mut open: bool| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                Dialog::new(egui::Id::unique("pearl-reduced"), "Example")
                    .theme(&theme)
                    .frame(
                        egui::Frame::new()
                            .fill(PEARL_FILL)
                            .corner_radius(24)
                            .inner_margin(16),
                    )
                    .show(ui.ctx(), &mut open, |ui| {
                        ui.set_width(320.0);
                        ui.label("Pearl content");
                    });
            },
        );
        output.textures_delta.clear();
        output
    };
    render(0.0, false);
    render(0.05, true);
    let immediate = render(0.06, true);
    let width = output_card_width(&immediate, screen).expect("reduced-motion Pearl card");
    assert!(
        width > 330.0,
        "reduced motion skips the Pearl scale, width={width}"
    );
    let text = output_text_size(&immediate, "Pearl content").expect("reduced-motion label");
    assert!(text.x > 50.0, "reduced motion skips the content scale");
}
