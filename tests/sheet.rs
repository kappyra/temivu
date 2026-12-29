use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use temivu::{Glass, InputMode, LiquidStyle, Sheet, Theme};

#[derive(Default)]
struct State {
    open: bool,
    applied: usize,
    background: usize,
}

fn view(ui: &mut egui::Ui, state: &mut State) {
    let theme = Theme::light();
    let State {
        open,
        applied,
        background,
    } = state;
    if ui.button("Background action").clicked() {
        *background += 1;
    }
    if ui.button("Open sheet").clicked() {
        *open = true;
    }
    Sheet::new(egui::Id::unique("filters-sheet"), "Filters", &theme)
        .description("Choose which items are shown.")
        .show(ui.ctx(), open, |ui| {
            if ui.button("Apply filters").clicked() {
                *applied += 1;
            }
        });
}

/// A painted rectangle with the geometry the sheet tests care about.
#[derive(Clone, Copy, Debug)]
struct PaintedRect {
    rect: egui::Rect,
    corner_radius: egui::CornerRadius,
    fill: egui::Color32,
}

fn collect_rects(shape: &egui::Shape, out: &mut Vec<PaintedRect>) {
    match shape {
        egui::Shape::Rect(rect) => out.push(PaintedRect {
            rect: rect.rect,
            corner_radius: rect.corner_radius,
            fill: rect.fill,
        }),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect_rects(shape, out);
            }
        }
        _ => {}
    }
}

fn painted_rects<S>(harness: &Harness<'_, S>) -> Vec<PaintedRect> {
    let mut rects = Vec::new();
    for clipped in &harness.output().shapes {
        collect_rects(&clipped.shape, &mut rects);
    }
    rects
}

/// The sheet's own surface: a card-filled rectangle spanning the panel.
fn sheet_surface<S>(harness: &Harness<'_, S>, fill: egui::Color32, min_width: f32) -> PaintedRect {
    painted_rects(harness)
        .into_iter()
        .find(|rect| rect.fill == fill && rect.rect.width() >= min_width)
        .unwrap_or_else(|| panic!("no painted surface with fill {fill:?}"))
}

/// A round control's painted background at a point (the close button).
fn round_control_at<S>(harness: &Harness<'_, S>, point: egui::Pos2) -> PaintedRect {
    painted_rects(harness)
        .into_iter()
        .find(|rect| {
            rect.rect.contains(point)
                && (30.0..=60.0).contains(&rect.rect.width())
                && (30.0..=60.0).contains(&rect.rect.height())
        })
        .unwrap_or_else(|| panic!("no round control painted at {point:?}"))
}

fn compact_view(ui: &mut egui::Ui, open: &mut bool) {
    Sheet::new(
        egui::Id::unique("compact-sheet"),
        "Filters",
        &Theme::light(),
    )
    .description("Choose which items are shown.")
    .show(ui.ctx(), open, |ui| {
        for index in 0..30 {
            ui.label(format!("Filter {index}"));
        }
    });
}

#[test]
fn escape_closes_the_sheet_and_restores_trigger_focus() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(640.0, 480.0))
        .build_ui_state(view, State::default());
    harness.run();
    harness.get_by_label("Open sheet").focus();
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(harness.state().open);

    let dialog = harness.get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters");
    assert!(dialog.accesskit_node().is_modal());
    assert!(
        dialog.is_focused(),
        "the sheet should receive focus when it opens"
    );
    harness.get_by_label("Close");

    let mut reached_content = false;
    for _ in 0..4 {
        harness.key_press(egui::Key::Tab);
        harness.run();
        assert!(
            !harness
                .get_by_label("Background action")
                .accesskit_node()
                .is_focused(),
            "focus must stay inside the modal sheet"
        );
        reached_content |= harness.get_by_label("Apply filters").is_focused();
    }
    assert!(reached_content, "Tab should reach the sheet's content");

    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(!harness.state().open);
    assert!(harness.query_by_label("Apply filters").is_none());
    assert!(harness.get_by_label("Open sheet").is_focused());
}

#[test]
fn backdrop_blocks_background_input_and_respects_dismiss_policy() {
    for dismissible in [true, false] {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(500.0, 300.0))
            .build_ui_state(
                move |ui, state: &mut State| {
                    let theme = Theme::light();
                    let State {
                        open,
                        applied,
                        background,
                    } = state;
                    if ui.button("Background action").clicked() {
                        *background += 1;
                    }
                    if ui.button("Open sheet").clicked() {
                        *open = true;
                    }
                    Sheet::new(egui::Id::unique("backdrop-sheet"), "Filters", &theme)
                        .barrier_dismissible(dismissible)
                        .show(ui.ctx(), open, |ui| {
                            if ui.button("Apply filters").clicked() {
                                *applied += 1;
                            }
                        });
                },
                State::default(),
            );
        harness.run();
        harness.get_by_label("Open sheet").click();
        harness.run();
        assert!(harness.state().open);

        harness.get_by_label("Background action").click();
        harness.run();
        assert_eq!(
            harness.state().background,
            0,
            "the backdrop must block clicks on the background"
        );
        assert_eq!(harness.state().open, !dismissible);
    }
}

#[test]
fn dismiss_button_closes_the_sheet_in_both_layouts() {
    for size in [egui::vec2(640.0, 480.0), egui::vec2(340.0, 300.0)] {
        let mut harness = Harness::builder()
            .with_size(size)
            .build_ui_state(view, State::default());
        harness.run();
        harness.get_by_label("Open sheet").click();
        harness.run_steps(3);
        assert!(harness.state().open);

        let sheet = harness
            .get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters")
            .rect();
        let close = harness.get_by_label("Close").rect();
        assert!(
            close.top() - sheet.top() < 32.0,
            "the close button belongs at the top of the sheet: sheet={sheet:?}, close={close:?}"
        );
        assert!(
            close.center().y < sheet.center().y,
            "the close button belongs in the header, not the footer"
        );

        harness.get_by_label("Close").click();
        harness.run();
        assert!(!harness.state().open);
        assert!(harness.query_by_label("Apply filters").is_none());
    }
}

#[test]
fn ui_close_inside_the_content_dismisses_the_sheet() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(640.0, 480.0))
        .build_ui_state(
            |ui, state: &mut State| {
                let theme = Theme::light();
                let State { open, applied, .. } = state;
                if ui.button("Open sheet").clicked() {
                    *open = true;
                }
                Sheet::new(egui::Id::unique("apply-sheet"), "Filters", &theme).show(
                    ui.ctx(),
                    open,
                    |ui| {
                        if ui.button("Apply filters").clicked() {
                            *applied += 1;
                            ui.close();
                        }
                    },
                );
            },
            State::default(),
        );
    harness.run();
    harness.get_by_label("Open sheet").click();
    harness.run();
    harness.get_by_label("Apply filters").click();
    harness.run();
    assert_eq!(harness.state().applied, 1);
    assert!(!harness.state().open);
}

#[test]
fn compact_sheet_is_full_width_flush_to_the_bottom_with_top_corners() {
    let theme = Theme::light();
    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 300.0))
        .build_ui_state(compact_view, true);
    harness.run();
    harness.run_steps(3);

    let sheet = harness
        .get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters")
        .rect();
    assert!(sheet.top() >= 0.0, "sheet={sheet:?}");
    assert!(
        (sheet.bottom() - 300.0).abs() < 0.5,
        "the compact sheet should meet the bottom edge: {sheet:?}"
    );
    assert!(
        (sheet.width() - 340.0).abs() < 0.5,
        "the compact sheet should span the window: {sheet:?}"
    );
    assert!(sheet.height() < 300.0);

    let surface = sheet_surface(&harness, theme.card, 250.0);
    assert_eq!(
        surface.corner_radius,
        egui::CornerRadius {
            nw: 30,
            ne: 30,
            sw: 0,
            se: 0,
        },
        "compact sheets round only their top corners"
    );
    assert!(
        (surface.rect.width() - 340.0).abs() < 1.0,
        "the painted surface should be full-width: {:?}",
        surface.rect
    );
    assert!(
        (surface.rect.bottom() - 300.0).abs() < 1.0,
        "the painted surface should be flush to the bottom: {:?}",
        surface.rect
    );

    let title = harness
        .get_by_role_and_label(egui::accesskit::Role::Heading, "Filters")
        .rect();
    let description = harness.get_by_label("Choose which items are shown.").rect();
    let close = harness.get_by_label("Close").rect();
    let content = harness.get_by_label("Filter 0").rect();

    assert!(
        description.top() >= title.bottom() - 1.0,
        "description should sit under the title: title={title:?}, description={description:?}"
    );
    assert!(
        close.top() < description.top(),
        "the close button should sit at the top, not below the text: close={close:?}, description={description:?}"
    );
    assert!(
        close.top() - sheet.top() < 32.0,
        "the close button should float in the sheet's top corner: sheet={sheet:?}, close={close:?}"
    );
    assert!(
        close.right() <= sheet.right() - 12.0 && close.right() > sheet.right() - 36.0,
        "the close button should be inset from the right edge: sheet={sheet:?}, close={close:?}"
    );
    assert!(
        (40.0..=44.5).contains(&close.width()) && (40.0..=44.5).contains(&close.height()),
        "the compact close button should be a round 40–44 point control: {close:?}"
    );
    assert!(
        close.bottom() < content.top(),
        "content should begin below the header: close={close:?}, content={content:?}"
    );
    assert!(harness.get_by_label("Filter 29").rect().top() > content.top());

    let control = round_control_at(&harness, close.center());
    assert_eq!(control.fill, theme.secondary);
    assert_eq!(control.corner_radius, egui::CornerRadius::same(22));
    assert!(
        !painted_rects(&harness).iter().any(|rect| {
            rect.rect.height() <= 6.0
                && (20.0..=50.0).contains(&rect.rect.width())
                && rect.rect.center().y < sheet.top() + 60.0
        }),
        "the compact sheet should not paint a drag grip"
    );
}

#[test]
fn compact_sheet_springs_back_from_a_short_header_drag_and_dismisses_after_a_long_one() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 300.0))
        .build_ui_state(compact_view, true);
    harness.run();
    harness.run_steps(3);
    let rest_surface = sheet_surface(&harness, Theme::light().card, 250.0).rect;
    let title = harness
        .get_by_role_and_label(egui::accesskit::Role::Heading, "Filters")
        .rect();

    // A short drag from the invisible top strip moves the surface but springs
    // back instead of dismissing.
    let strip_start = egui::pos2(rest_surface.left() + 40.0, rest_surface.top() + 8.0);
    let short = strip_start + egui::vec2(0.0, 30.0);
    harness.event(egui::Event::PointerMoved(strip_start));
    harness.drag_at(strip_start);
    harness.event(egui::Event::PointerMoved(short));
    harness.run_steps(3);
    assert!(*harness.state(), "a short drag should not dismiss");
    let dragged_surface = sheet_surface(&harness, Theme::light().card, 250.0).rect;
    assert!(
        dragged_surface.top() > rest_surface.top() + 10.0,
        "dragging the header should move the sheet: rest={rest_surface:?}, dragged={dragged_surface:?}"
    );
    harness.drop_at(short);
    harness.run();
    assert!(
        *harness.state(),
        "releasing below the dismiss threshold should spring back"
    );
    harness.run_steps(40);
    let restored = sheet_surface(&harness, Theme::light().card, 250.0).rect;
    assert!(
        (restored.top() - rest_surface.top()).abs() < 1.0,
        "the sheet should return to its resting position: rest={rest_surface:?}, restored={restored:?}"
    );

    // A long downward drag on the title dismisses the sheet.
    let start = title.center();
    let destination = start + egui::vec2(0.0, 85.0);
    harness.event(egui::Event::PointerMoved(start));
    harness.drag_at(start);
    harness.event(egui::Event::PointerMoved(destination));
    harness.run_steps(3);
    assert!(*harness.state());
    harness.drop_at(destination);
    harness.run();
    assert!(
        !*harness.state(),
        "a long downward drag on the header should dismiss the sheet"
    );
    assert!(harness.query_by_label("Apply filters").is_none());
}

#[test]
fn dragging_from_the_close_button_does_not_drag_the_sheet() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 300.0))
        .build_ui_state(compact_view, true);
    harness.run();
    harness.run_steps(3);
    let close = harness.get_by_label("Close").rect();
    let start = close.center();
    let destination = start + egui::vec2(0.0, 85.0);
    harness.event(egui::Event::PointerMoved(start));
    harness.drag_at(start);
    harness.event(egui::Event::PointerMoved(destination));
    harness.run_steps(3);
    harness.drop_at(destination);
    harness.run();
    assert!(
        *harness.state(),
        "the header drag zone must not swallow the close control"
    );
}

#[test]
fn input_mode_selects_the_layout_explicitly() {
    let theme = Theme::light();

    // A narrow window forced to the desktop layout keeps its floating panel.
    let mut desktop = Harness::builder()
        .with_size(egui::vec2(400.0, 400.0))
        .build_ui_state(
            |ui, open| {
                Sheet::new(
                    egui::Id::unique("forced-desktop-sheet"),
                    "Filters",
                    &Theme::light(),
                )
                .input_mode(InputMode::Desktop)
                .show(ui.ctx(), open, |ui| {
                    ui.label("Sheet content");
                });
            },
            true,
        );
    desktop.run();
    desktop.run_steps(3);
    let sheet = desktop
        .get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters")
        .rect();
    assert!(
        (sheet.width() - 344.0).abs() < 1.0,
        "the desktop layout keeps its side insets on a narrow window: {sheet:?}"
    );
    assert!(
        (sheet.bottom() - 376.0).abs() < 1.0,
        "the desktop layout keeps its bottom inset: {sheet:?}"
    );
    let surface = sheet_surface(&desktop, theme.card, 250.0);
    assert_eq!(surface.corner_radius, egui::CornerRadius::same(28));

    // A wide window forced to the compact layout becomes a full-width sheet.
    let mut touch = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .build_ui_state(
            |ui, open| {
                Sheet::new(
                    egui::Id::unique("forced-touch-sheet"),
                    "Filters",
                    &Theme::light(),
                )
                .input_mode(InputMode::Touch)
                .show(ui.ctx(), open, |ui| {
                    ui.label("Sheet content");
                });
            },
            true,
        );
    touch.run();
    touch.run_steps(3);
    let sheet = touch
        .get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters")
        .rect();
    assert!(
        (sheet.width() - 900.0).abs() < 0.5,
        "the compact layout spans the window even when it is wide: {sheet:?}"
    );
    assert!(
        (sheet.bottom() - 600.0).abs() < 0.5,
        "the compact layout sits on the bottom edge: {sheet:?}"
    );
    let surface = sheet_surface(&touch, theme.card, 600.0);
    assert_eq!(
        surface.corner_radius,
        egui::CornerRadius {
            nw: 30,
            ne: 30,
            sw: 0,
            se: 0,
        }
    );
}

#[test]
fn close_button_is_an_accessible_keyboard_button() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(640.0, 480.0))
        .build_ui_state(view, State::default());
    harness.run();
    harness.get_by_label("Open sheet").click();
    harness.run_steps(3);

    let close = harness.get_by_role_and_label(egui::accesskit::Role::Button, "Close");
    close.focus();
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(
        !harness.state().open,
        "Enter on the focused Close button should dismiss"
    );
    assert!(harness.query_by_label("Apply filters").is_none());
}

#[test]
fn width_is_clamped_on_a_narrow_window() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(200.0, 300.0))
        .build_ui_state(view, State::default());
    harness.run();
    harness.get_by_label("Open sheet").click();
    harness.run_steps(3);

    let sheet = harness
        .get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters")
        .rect();
    assert!(
        (sheet.width() - 200.0).abs() < 0.5,
        "sheet width {} should be clamped to the narrow window",
        sheet.width()
    );
    assert!(
        sheet.width() > 100.0,
        "the sheet should keep a usable width"
    );
    assert!((sheet.bottom() - 300.0).abs() < 0.5);
    harness.get_by_label("Close");
    harness.get_by_label("Apply filters");
}

#[test]
fn desktop_sheet_is_a_floating_panel_with_the_same_header() {
    let theme = Theme::light();
    let mut harness = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .build_ui_state(view, State::default());
    harness.run();
    harness.get_by_label("Open sheet").click();
    harness.run_steps(3);

    let sheet = harness
        .get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters")
        .rect();
    assert!(
        (sheet.width() - 560.0).abs() < 1.0,
        "desktop sheets default to 560 points: {sheet:?}"
    );
    assert!(
        (sheet.left() - 170.0).abs() < 1.0 && (sheet.right() - 730.0).abs() < 1.0,
        "desktop panels float in the center: {sheet:?}"
    );
    assert!(
        (sheet.bottom() - 572.0).abs() < 1.0,
        "desktop panels keep a bottom inset: {sheet:?}"
    );

    let surface = sheet_surface(&harness, theme.card, 400.0);
    assert_eq!(
        surface.corner_radius,
        egui::CornerRadius::same(28),
        "desktop panels use the same large radius on all corners"
    );

    let title = harness
        .get_by_role_and_label(egui::accesskit::Role::Heading, "Filters")
        .rect();
    let description = harness.get_by_label("Choose which items are shown.").rect();
    let close = harness.get_by_label("Close").rect();
    assert!(
        description.top() >= title.bottom() - 1.0,
        "description should sit under the title: title={title:?}, description={description:?}"
    );
    assert!(close.top() < description.top());
    assert!(close.top() - sheet.top() < 40.0);
    assert!(close.right() <= sheet.right() - 20.0);
    assert!(close.bottom() < harness.get_by_label("Apply filters").rect().top());
    assert!((40.0..=48.5).contains(&close.width()));
}

#[test]
fn max_width_builder_caps_the_panel() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .build_ui_state(
            |ui, open| {
                Sheet::new(egui::Id::unique("narrow-panel"), "Filters", &Theme::light())
                    .max_width(360.0)
                    .show(ui.ctx(), open, |ui| {
                        ui.label("Sheet content");
                    });
            },
            true,
        );
    harness.run();
    harness.run_steps(3);
    let sheet = harness
        .get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters")
        .rect();
    assert!(
        (sheet.width() - 360.0).abs() < 1.0,
        "max_width should cap the desktop panel: {sheet:?}"
    );
    assert!((sheet.left() - 270.0).abs() < 1.0);
}

#[test]
fn dismiss_button_false_hides_the_close_control() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 300.0))
        .build_ui_state(
            |ui, open| {
                Sheet::new(
                    egui::Id::unique("no-close-sheet"),
                    "Filters",
                    &Theme::light(),
                )
                .dismiss_button(false)
                .description("Choose which items are shown.")
                .show(ui.ctx(), open, |ui| {
                    ui.label("Sheet content");
                });
            },
            true,
        );
    harness.run();
    harness.run_steps(3);
    let sheet = harness
        .get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters")
        .rect();
    assert!(harness.query_by_label("Close").is_none());
    let title = harness
        .get_by_role_and_label(egui::accesskit::Role::Heading, "Filters")
        .rect();
    assert!(
        (title.left() - (sheet.left() + 21.0)).abs() < 2.0,
        "the title stays left-aligned in the header: title={title:?}, sheet={sheet:?}"
    );
    assert!(
        harness
            .query_by_label("Choose which items are shown.")
            .is_some()
    );
    harness.get_by_label("Sheet content");

    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(!*harness.state());
}

#[test]
fn frame_builder_replaces_the_default_sheet_surface() {
    let custom = egui::Color32::from_rgb(250, 240, 230);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .build_ui_state(
            move |ui, open| {
                Sheet::new(egui::Id::unique("framed-sheet"), "Filters", &Theme::light())
                    .frame(
                        egui::Frame::new()
                            .fill(custom)
                            .corner_radius(12)
                            .inner_margin(egui::Margin::same(24)),
                    )
                    .description("Choose which items are shown.")
                    .show(ui.ctx(), open, |ui| {
                        ui.label("Sheet content");
                    });
            },
            true,
        );
    harness.run();
    harness.run_steps(3);
    let surface = sheet_surface(&harness, custom, 400.0);
    assert_eq!(surface.corner_radius, egui::CornerRadius::same(12));
    assert!(harness.get_by_label("Close").rect().top() < surface.rect.center().y);
    harness.get_by_label("Sheet content");
}

#[test]
fn close_button_uses_the_glass_material_when_a_glass_context_is_set() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(360.0, 400.0))
        .build_ui_state(
            |ui, open| {
                Glass::set_context(ui.ctx(), Some(Glass::frost()));
                Sheet::new(egui::Id::unique("glass-sheet"), "Filters", &Theme::light()).show(
                    ui.ctx(),
                    open,
                    |ui| {
                        ui.label("Sheet content");
                    },
                );
            },
            true,
        );
    harness.run();
    harness.run_steps(3);
    let close = harness.get_by_label("Close").rect();
    let control = round_control_at(&harness, close.center());
    assert_eq!(control.corner_radius, egui::CornerRadius::same(22));
    assert!(
        control.fill.a() < 255,
        "the close button should use translucent glass in a glass context: {:?}",
        control.fill
    );
}

#[test]
fn motion_override_still_opens_and_closes() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(360.0, 400.0))
        .build_ui_state(
            |ui, open| {
                Sheet::new(egui::Id::unique("motion-sheet"), "Filters", &Theme::light())
                    .motion(LiquidStyle::pearl())
                    .show(ui.ctx(), open, |ui| {
                        ui.label("Sheet content");
                    });
            },
            true,
        );
    harness.run();
    harness.run_steps(5);
    harness.get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters");
    harness.get_by_label("Close").click();
    harness.run();
    harness.run();
    assert!(!*harness.state());
    assert!(harness.query_by_label("Sheet content").is_none());
}

#[test]
fn reduced_motion_still_opens_and_closes() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(360.0, 400.0))
        .build_ui_state(
            |ui, open| {
                let mut theme = Theme::light();
                theme.motion.reduced_motion = true;
                Sheet::new(egui::Id::unique("reduced-sheet"), "Filters", &theme).show(
                    ui.ctx(),
                    open,
                    |ui| {
                        ui.label("Sheet content");
                    },
                );
            },
            true,
        );
    harness.run();
    let sheet = harness
        .get_by_role_and_label(egui::accesskit::Role::Dialog, "Filters")
        .rect();
    assert!((sheet.width() - 360.0).abs() < 0.5);
    assert!((sheet.bottom() - 400.0).abs() < 0.5);
    harness.get_by_label("Close").click();
    harness.run();
    harness.run();
    assert!(!*harness.state());
    assert!(harness.query_by_label("Sheet content").is_none());
}
