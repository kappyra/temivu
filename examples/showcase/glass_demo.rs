use egui::{Color32, ColorImage, Context, Frame, Rect, TextureHandle, TextureOptions, Ui, Vec2};
use temivu::{
    AdaptiveGrid, Button, ButtonVariant, Glass, GlassBackdrop, GlassTuning, LightSurface, Slider,
    Switch, Theme, Vesper, motion::ElasticDrag,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Preset {
    Opal,
    Frost,
    ClearFrost,
    SoftPrism,
    Prism,
}

impl Preset {
    const ALL: [Self; 5] = [
        Self::Opal,
        Self::Frost,
        Self::ClearFrost,
        Self::SoftPrism,
        Self::Prism,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Frost => "Frost",
            Self::ClearFrost => "Clear Frost",
            Self::SoftPrism => "Soft Prism",
            Self::Prism => "Prism",
            Self::Opal => "Opal",
        }
    }

    fn material(self) -> Glass {
        match self {
            Self::Frost => Glass::frost(),
            Self::ClearFrost => Glass::clear_frost(),
            Self::SoftPrism => Glass::soft_prism(),
            Self::Prism => Glass::prism(),
            Self::Opal => Glass::opal(),
        }
    }

    fn is_frost(self) -> bool {
        matches!(self, Self::Frost | Self::ClearFrost)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SampleKind {
    #[default]
    BottomBar,
    Control,
    Toolbar,
    Menu,
}

impl SampleKind {
    const ALL: [Self; 4] = [Self::BottomBar, Self::Control, Self::Toolbar, Self::Menu];

    fn label(self) -> &'static str {
        match self {
            Self::BottomBar => "Bottom bar",
            Self::Control => "Control",
            Self::Toolbar => "Toolbar",
            Self::Menu => "Menu",
        }
    }

    fn geometry(self, stage: Rect) -> (Vec2, u8) {
        let (width, height, radius): (f32, f32, u8) = match self {
            Self::BottomBar => (300.0, 64.0, 32),
            Self::Control => (44.0, 44.0, 22),
            Self::Toolbar => (244.0, 48.0, 24),
            Self::Menu => (210.0, 146.0, 25),
        };
        (
            Vec2::new(width.min((stage.width() - 12.0).max(0.0)), height),
            radius,
        )
    }

    fn paint_content(
        self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &Theme,
        split_y: Option<f32>,
    ) {
        let font = egui::FontId::proportional(14.0);
        match self {
            Self::BottomBar => paint_bottom_bar(painter, rect, theme, split_y),
            Self::Control | Self::Toolbar => {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    if self == Self::Control {
                        "+"
                    } else {
                        "Browse    Library    Queue"
                    },
                    font,
                    theme.foreground,
                );
            }
            Self::Menu => {
                for (index, label) in ["Open preview", "Pin item", "Copy reference"]
                    .into_iter()
                    .enumerate()
                {
                    let y = rect.top() + 33.0 + index as f32 * 40.0;
                    painter.text(
                        egui::pos2(rect.left() + 18.0, y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        font.clone(),
                        theme.foreground,
                    );
                    if index < 2 {
                        painter.hline(
                            rect.left() + 16.0..=rect.right() - 16.0,
                            y + 20.0,
                            egui::Stroke::new(1.0, theme.foreground.gamma_multiply(0.13)),
                        );
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum NavIcon {
    Home,
    Gamepad,
    Apps,
    Services,
    Profile,
}

/// Paint a floating bottom-navigation capsule like the reference: five
/// icon-and-label destinations with a soft active capsule behind the first.
fn paint_bottom_bar(painter: &egui::Painter, rect: Rect, theme: &Theme, split_y: Option<f32>) {
    let items = [
        ("Explore", NavIcon::Home),
        ("Games", NavIcon::Gamepad),
        ("Apps", NavIcon::Apps),
        ("Services", NavIcon::Services),
        ("Me", NavIcon::Profile),
    ];
    // The demo page is dark above the media split and light below it, so the
    // icons (upper row) and labels (lower row) read against their own half of
    // the frosted capsule. Dragging the sample across the split updates them.
    let icon_y = rect.top() + 22.0;
    let label_y = rect.top() + 45.0;
    let icon_on_dark = split_y.is_some_and(|split| icon_y < split);
    let label_on_dark = split_y.is_some_and(|split| label_y < split);
    let active_dark = Color32::from_rgb(122, 176, 255);
    let active_light = Color32::from_rgb(10, 99, 243);
    let icon_active = if icon_on_dark {
        active_dark
    } else {
        active_light
    };
    let label_active = if label_on_dark {
        active_dark
    } else {
        active_light
    };
    let item_width = rect.width() / items.len() as f32;
    let label_font = egui::FontId::proportional(10.5);
    for (index, (label, icon)) in items.into_iter().enumerate() {
        let center = egui::pos2(
            rect.left() + item_width * (index as f32 + 0.5),
            rect.center().y,
        );
        let selected = index == 0;
        let icon_color = if selected {
            icon_active
        } else if icon_on_dark {
            Color32::from_white_alpha(240)
        } else {
            theme.foreground
        };
        let label_color = if selected {
            label_active
        } else if label_on_dark {
            Color32::from_white_alpha(240)
        } else {
            theme.foreground
        };
        if selected {
            let capsule = Rect::from_center_size(
                center,
                egui::vec2((item_width - 8.0).min(54.0), rect.height() - 12.0),
            );
            painter.rect_filled(
                capsule,
                22.0,
                icon_active.gamma_multiply(if icon_on_dark { 0.22 } else { 0.14 }),
            );
        }
        let cutout = if selected {
            Color32::WHITE
        } else if icon_on_dark {
            Color32::from_rgb(30, 32, 44)
        } else {
            theme.card
        };
        paint_nav_icon(
            painter,
            icon,
            egui::pos2(center.x, rect.top() + 22.0),
            icon_color,
            cutout,
        );
        painter.text(
            egui::pos2(center.x, rect.top() + 45.0),
            egui::Align2::CENTER_CENTER,
            label,
            label_font.clone(),
            label_color,
        );
    }
}

fn paint_nav_icon(
    painter: &egui::Painter,
    icon: NavIcon,
    center: egui::Pos2,
    color: Color32,
    cutout: Color32,
) {
    let at = |x: f32, y: f32| center + egui::vec2(x, y);
    match icon {
        NavIcon::Home => {
            painter.add(egui::Shape::convex_polygon(
                vec![at(-8.0, 0.0), at(0.0, -8.5), at(8.0, 0.0)],
                color,
                egui::Stroke::NONE,
            ));
            painter.rect_filled(Rect::from_min_max(at(-5.5, -0.5), at(5.5, 9.0)), 2.2, color);
            painter.rect_filled(Rect::from_min_max(at(-2.2, 2.8), at(2.2, 9.0)), 1.6, cutout);
        }
        NavIcon::Gamepad => {
            painter.rect_filled(
                Rect::from_center_size(at(0.0, 0.6), egui::vec2(20.0, 11.0)),
                5.5,
                color,
            );
            let plus = egui::Stroke::new(1.6, cutout);
            painter.line_segment([at(-6.0, 0.6), at(-2.0, 0.6)], plus);
            painter.line_segment([at(-4.0, -1.4), at(-4.0, 2.6)], plus);
            for (x, y) in [(2.2, -0.8), (4.2, 0.9), (2.8, 2.1)] {
                painter.circle_filled(at(x, y), 1.1, cutout);
            }
        }
        NavIcon::Apps => {
            painter.rect_filled(
                Rect::from_center_size(center, Vec2::splat(16.0)),
                4.5,
                color,
            );
            painter.add(egui::Shape::line(
                vec![
                    at(-3.3, -4.0),
                    at(-3.3, 0.4),
                    at(-2.0, 2.2),
                    at(0.0, 2.8),
                    at(2.0, 2.2),
                    at(3.3, 0.4),
                    at(3.3, -4.0),
                ],
                egui::Stroke::new(1.8, cutout),
            ));
        }
        NavIcon::Services => {
            painter.circle_filled(at(0.5, 0.5), 5.6, color);
            for index in 0..10 {
                let angle = index as f32 * std::f32::consts::TAU / 10.0;
                painter.circle_filled(at(angle.cos() * 8.9, angle.sin() * 8.9), 1.15, color);
            }
        }
        NavIcon::Profile => {
            painter.circle_filled(at(0.0, -4.2), 3.8, color);
            painter.rect_filled(
                Rect::from_center_size(at(0.0, 5.8), egui::vec2(15.0, 8.5)),
                4.2,
                color,
            );
        }
    }
}

pub(super) struct GlassDemo {
    pub enabled: bool,
    pub reveal_studio: bool,
    tint: [f64; Preset::ALL.len()],
    preset: Preset,
    tuning: [GlassTuning; Preset::ALL.len()],
    artwork: Option<Artwork>,
    motion: [SampleMotion; Preset::ALL.len()],
    move_backdrop: bool,
    backdrop_phase: f32,
    sample: SampleKind,
    photo_backdrop: bool,
    selected_button: Option<Preset>,
}

impl Default for GlassDemo {
    fn default() -> Self {
        Self {
            enabled: false,
            reveal_studio: false,
            tint: Preset::ALL.map(|preset| f64::from(preset.material().tint())),
            preset: Preset::SoftPrism,
            tuning: Preset::ALL.map(|preset| preset.material().tuning()),
            artwork: None,
            motion: Default::default(),
            move_backdrop: false,
            backdrop_phase: 0.0,
            sample: SampleKind::default(),
            photo_backdrop: false,
            selected_button: None,
        }
    }
}

impl GlassDemo {
    /// Select the adaptive Opal material for the live preview.
    #[cfg_attr(target_os = "android", allow(dead_code))] // `--opal` is desktop-only.
    pub fn select_opal(&mut self) {
        self.preset = Preset::Opal;
    }

    fn material(&self, preset: Preset) -> Glass {
        preset
            .material()
            .with_tint(self.tint[preset as usize] as f32)
            .with_tuning(self.tuning[preset as usize])
    }

    pub fn apply(&self, ctx: &Context, high_contrast: bool) {
        let glass = (self.enabled && !high_contrast).then(|| self.material(self.preset));
        Glass::set_context(ctx, glass);
    }

    pub fn settings(&mut self, ui: &mut Ui, theme: &Theme, high_contrast: bool) {
        ui.add_space(10.0);
        Switch::new(&mut self.enabled, theme)
            .label("Glass surfaces")
            .description("Choose a material for navigation and overlays.")
            .show(ui);
        if self.enabled && high_contrast {
            ui.label("High contrast uses opaque surfaces.");
        } else if self.enabled {
            ui.horizontal_wrapped(|ui| {
                for preset in Preset::ALL {
                    let variant = if self.preset == preset {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    };
                    let response = Button::new(preset.label(), theme).variant(variant).show(ui);
                    if response.clicked() {
                        self.preset = preset;
                    }
                    ui.ctx().accesskit_node_builder(response.id, |node| {
                        node.set_selected(self.preset == preset);
                    });
                }
            });
            Slider::new(&mut self.tint[self.preset as usize], theme)
                .expect("the tint stays within the slider range")
                .label("Glass tint")
                .filled(true)
                .show(ui);
            ui.collapsing("Optical settings", |ui| {
                let tuning = &mut self.tuning[self.preset as usize];
                tuning_slider(ui, theme, "Backdrop blur", &mut tuning.blur);
                if !self.preset.is_frost() {
                    tuning_slider(ui, theme, "Refraction", &mut tuning.refraction);
                }
                tuning_slider(ui, theme, "Rim", &mut tuning.rim);
            });
        }
        self.apply(ui.ctx(), high_contrast);
    }

    pub fn preview(&mut self, ui: &mut Ui, theme: &Theme) {
        if Glass::context(ui.ctx()).is_none() {
            return;
        }
        if ui.is_visible() && std::mem::take(&mut self.reveal_studio) {
            let top = ui.cursor().min - egui::vec2(0.0, 60.0);
            ui.scroll_to_rect(Rect::from_min_size(top, Vec2::ZERO), Some(egui::Align::Min));
        }
        super::studio_panel(
            ui,
            theme,
            "Glass studio",
            "Compare how each material handles edges, text, and color.",
            |ui| {
                let full_motion = theme.motion.animations_enabled(ui.ctx());
                ui.horizontal_wrapped(|ui| {
                    for kind in SampleKind::ALL {
                        let variant = if self.sample == kind {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        };
                        let button = Button::new(kind.label(), theme).variant(variant).show(ui);
                        if button.clicked() {
                            self.sample = kind;
                        }
                        ui.ctx().accesskit_node_builder(button.id, |node| {
                            node.set_label(format!("{} glass sample", kind.label()));
                            node.set_selected(self.sample == kind);
                        });
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    Switch::new(&mut self.photo_backdrop, theme)
                        .label("Use photo")
                        .show(ui);
                    ui.add_enabled_ui(full_motion, |ui| {
                        Switch::new(&mut self.move_backdrop, theme)
                            .label("Move backdrop")
                            .show(ui);
                    });
                });
                ui.add_space(10.0);
                let materials = Preset::ALL.map(|preset| self.material(preset));
                let mut pan = None;
                let mut sample = |ui: &mut Ui, preset: Preset| {
                    let title = match preset {
                        Preset::Frost => "Frost glassmorphism",
                        Preset::ClearFrost => "Clear Frost glassmorphism",
                        Preset::SoftPrism => "Soft Prism optical glass",
                        Preset::Prism => "Prism optical glass",
                        Preset::Opal => "Opal adaptive glass",
                    };
                    ui.label(egui::RichText::new(title).strong());
                    ui.add_space(3.0);
                    let (rect, stage) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 188.0),
                        egui::Sense::hover(),
                    );
                    let index = preset as usize;
                    if ui.is_rect_visible(rect) && rect.width() > 12.0 {
                        let pan = *pan.get_or_insert_with(|| {
                            if self.move_backdrop && full_motion {
                                let dt = ui.input(|input| input.stable_dt).min(0.05);
                                self.backdrop_phase =
                                    (self.backdrop_phase + dt * 0.68) % std::f32::consts::TAU;
                                ui.ctx().request_repaint();
                            }
                            egui::vec2(
                                0.52 * self.backdrop_phase.sin() - 0.35,
                                (self.backdrop_phase * 2.0).sin(),
                            )
                        });
                        let kind = self.sample;
                        let (size, radius) = kind.geometry(rect);
                        let (sample, handle) =
                            self.motion[index].sample(ui, &stage, size, title, theme);
                        let artwork = self.artwork.get_or_insert_with(|| Artwork::new(ui.ctx()));
                        artwork.paint(
                            ui,
                            theme,
                            (rect, pan, self.photo_backdrop),
                            (sample, &handle, kind, radius),
                            (preset, materials[index]),
                        );
                    }
                    Slider::new(&mut self.tint[index], theme)
                        .expect("the tint stays within the slider range")
                        .label(match preset {
                            Preset::Frost => "Frost tint",
                            Preset::ClearFrost => "Clear Frost tint",
                            Preset::SoftPrism => "Soft Prism tint",
                            Preset::Prism => "Prism tint",
                            Preset::Opal => "Opal tint",
                        })
                        .filled(true)
                        .show(ui);
                };
                AdaptiveGrid::new(304.0).max_columns(2).show(
                    ui,
                    "glass-sample-grid",
                    Preset::ALL.len(),
                    |ui, index| sample(ui, Preset::ALL[index]),
                );
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Glass buttons").strong());
                let slot = ui.painter().add(egui::Shape::Noop);
                let board = Frame::new().inner_margin(14).show(ui, |ui| {
                    AdaptiveGrid::new(if theme.touch { 130.0 } else { 102.0 })
                        .max_columns(2)
                        .show(ui, "glass-button-grid", Preset::ALL.len(), |ui, index| {
                            let preset = Preset::ALL[index];
                            let button = ui
                                .vertical_centered(|ui| {
                                    Button::new(preset.label(), theme)
                                        .glass(Some(materials[index]))
                                        .show(ui)
                                })
                                .inner;
                            ui.ctx().accesskit_node_builder(button.id, |node| {
                                node.set_label(format!("Try {} button", preset.label()));
                            });
                            if button.clicked() {
                                self.selected_button = Some(preset);
                            }
                        });
                });
                if ui.is_rect_visible(board.response.rect) {
                    let artwork = self.artwork.get_or_insert_with(|| Artwork::new(ui.ctx()));
                    let (background, _) =
                        artwork.backdrop(board.response.rect, pan.unwrap_or(Vec2::ZERO));
                    ui.painter().set(slot, background);
                }
                if let Some(preset) = self.selected_button {
                    ui.label(format!("{} selected", preset.label()));
                }
            },
        );
    }
}

fn tuning_slider(ui: &mut Ui, theme: &Theme, label: &str, multiplier: &mut f32) {
    let mut position = f64::from(*multiplier) * 0.5;
    if Slider::new(&mut position, theme)
        .expect("the multiplier stays within its slider range")
        .label(label)
        .filled(true)
        .show(ui)
        .changed()
    {
        *multiplier = (position * 2.0) as f32;
    }
}

#[derive(Default)]
struct SampleMotion {
    position: Vec2,
}

impl SampleMotion {
    fn sample(
        &mut self,
        ui: &Ui,
        stage: &egui::Response,
        size: Vec2,
        label: &str,
        theme: &Theme,
    ) -> (Rect, egui::Response) {
        let travel = ((stage.rect.size() - size) * 0.5 - Vec2::splat(8.0)).max(Vec2::ZERO);
        let sample_at =
            |position: Vec2| Rect::from_center_size(stage.rect.center() + position * travel, size);
        let handle = ui.interact(
            sample_at(self.position),
            stage.id.with("glass-sample"),
            egui::Sense::click_and_drag(),
        );
        handle.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Unknown, true, format!("Drag {label}"))
        });
        if handle.has_focus() && !handle.dragged() {
            self.position += ui.input_mut(|input| {
                let mut step =
                    |key| f32::from(input.consume_key(egui::Modifiers::NONE, key)) * 0.14;
                egui::vec2(
                    step(egui::Key::ArrowRight) - step(egui::Key::ArrowLeft),
                    step(egui::Key::ArrowDown) - step(egui::Key::ArrowUp),
                )
            });
            self.position = self.position.clamp(-Vec2::splat(1.0), Vec2::splat(1.0));
        }
        let cursor = if handle.dragged() {
            egui::CursorIcon::Grabbing
        } else {
            egui::CursorIcon::Grab
        };
        let handle = handle.on_hover_cursor(cursor);
        let resting = sample_at(self.position);
        let offset = ElasticDrag::new(travel * (Vec2::splat(1.0) - self.position.abs()))
            .offset(&handle, theme.motion);
        (resting.translate(offset), handle)
    }
}

struct Artwork {
    scene: TextureHandle,
    filtered: [TextureHandle; Preset::ALL.len()],
}

impl Artwork {
    fn new(ctx: &Context) -> Self {
        // Decode the artwork once and share it across the samples.
        let scene = image::load_from_memory_with_format(
            include_bytes!("assets/glass-studio.png"),
            image::ImageFormat::Png,
        )
        .expect("valid embedded Glass Studio image");
        let to_color = |image: image::RgbaImage| {
            ColorImage::from_rgba_unmultiplied(
                [image.width() as usize, image.height() as usize],
                image.as_raw(),
            )
        };
        let fallback = scene.resize_exact(320, 180, image::imageops::FilterType::Triangle);
        let filtered = Preset::ALL.map(|preset| {
            let sigma = match preset {
                Preset::Frost => 8.0,
                Preset::ClearFrost => 4.8,
                Preset::SoftPrism => 4.2,
                Preset::Prism => 1.7,
                Preset::Opal => 9.0,
            };
            ctx.load_texture(
                preset.label(),
                to_color(fallback.blur(sigma).into_rgba8()),
                TextureOptions::LINEAR,
            )
        });
        Self {
            scene: ctx.load_texture(
                "glass-studio",
                to_color(scene.into_rgba8()),
                TextureOptions::LINEAR,
            ),
            filtered,
        }
    }

    fn backdrop(&self, rect: Rect, pan: Vec2) -> (egui::Shape, Rect) {
        let photo = egui::vec2(800.0, 450.0);
        let scale = (rect.width() / photo.x).max(rect.height() / photo.y) * 1.25;
        let size = photo * scale;
        let offset = (size - rect.size()) * 0.42 * pan;
        let image_bounds = Rect::from_center_size(rect.center() + offset, size);
        let uv = Rect::from_min_max(
            ((rect.min - image_bounds.min) / size).to_pos2(),
            ((rect.max - image_bounds.min) / size).to_pos2(),
        );
        let shape = egui::Shape::Rect(
            egui::epaint::RectShape::filled(rect, 19, Color32::WHITE)
                .with_texture(self.scene.id(), uv),
        );
        (shape, image_bounds)
    }

    fn paint(
        &self,
        ui: &Ui,
        theme: &Theme,
        (rect, pan, use_photo): (Rect, Vec2, bool),
        (sample, handle, kind, radius): (Rect, &egui::Response, SampleKind, u8),
        (preset, glass): (Preset, Glass),
    ) {
        let painter = ui.painter();
        let split_y = (kind == SampleKind::BottomBar && !use_photo).then(|| bottom_bar_split(rect));
        let backdrop = if use_photo {
            let (background, image_bounds) = self.backdrop(rect, pan);
            painter.add(background);
            Some(GlassBackdrop {
                texture: self.filtered[preset as usize].id(),
                bounds: image_bounds,
            })
        } else {
            if kind == SampleKind::BottomBar {
                paint_page_backdrop(painter, rect, pan);
            } else {
                paint_contrast_backdrop(painter, rect, pan);
            }
            None
        };
        glass.paint(
            painter,
            theme,
            sample,
            Frame::new()
                .fill(theme.card)
                .stroke(egui::Stroke::new(1.0, theme.border))
                .corner_radius(radius),
            backdrop,
        );
        let lighting =
            Vesper::context(ui.ctx()).or_else(|| (!preset.is_frost()).then(Vesper::subtle));
        if let Some(lighting) = lighting {
            lighting.paint_on_surface(
                painter,
                theme,
                handle,
                sample,
                radius.into(),
                LightSurface::Glass,
            );
        }
        kind.paint_content(&painter.with_clip_rect(sample), sample, theme, split_y);
    }
}

fn paint_contrast_backdrop(painter: &egui::Painter, rect: Rect, pan: Vec2) {
    let painter = painter.with_clip_rect(rect);
    let colors = [
        Color32::from_rgb(29, 73, 165),
        Color32::from_rgb(128, 169, 207),
        Color32::from_rgb(248, 237, 223),
        Color32::from_rgb(226, 69, 98),
    ];
    let offset = 0.045 * rect.width() * (pan.x + 0.35);
    let band = rect.width() * 0.25;
    for (index, color) in colors.into_iter().enumerate() {
        let x = rect.left() + index as f32 * band + offset;
        let left = if index == 0 { rect.left() } else { x };
        let right = if index == 3 { rect.right() } else { x + band };
        let left_radius = if index == 0 { 16 } else { 0 };
        let right_radius = if index == 3 { 16 } else { 0 };
        painter.rect_filled(
            rect.with_min_x(left).with_max_x(right),
            egui::CornerRadius {
                nw: left_radius,
                ne: right_radius,
                sw: left_radius,
                se: right_radius,
            },
            color,
        );
    }
    for index in 0..10 {
        let y = rect.center().y - 35.0 + index as f32 * 10.0 + 8.0 * pan.y;
        painter.hline(
            rect.x_range(),
            y,
            egui::Stroke::new(1.0, Color32::from_white_alpha(90)),
        );
    }
    painter.text(
        rect.center() + egui::vec2(offset, rect.height() * 0.11 + 8.0 * pan.y),
        egui::Align2::CENTER_CENTER,
        "UNDER THE GLASS",
        egui::FontId::proportional(38.0),
        Color32::BLACK,
    );
}

fn bottom_bar_split(stage: Rect) -> f32 {
    stage.center().y + 8.0
}

/// A light content page topped by a dark media band, so a bottom bar placed
/// across the split sits over dark artwork above and light rows below.
fn paint_page_backdrop(painter: &egui::Painter, rect: Rect, pan: Vec2) {
    let painter = painter.with_clip_rect(rect);
    painter.rect_filled(rect, 0.0, Color32::from_rgb(243, 244, 246));
    let shift = egui::vec2(10.0 * pan.x, 6.0 * pan.y);
    let split = bottom_bar_split(rect);
    let band = Rect::from_min_max(
        egui::pos2(rect.left() - 40.0, rect.top() - 40.0),
        egui::pos2(rect.right() + 40.0, split),
    );
    painter.rect_filled(band, 0.0, Color32::from_rgb(36, 30, 42));
    // Broad poster colors that dissolve into soft fields under the blur.
    painter.circle_filled(
        egui::pos2(rect.left() + rect.width() * 0.24, split - 46.0) + shift,
        rect.height() * 0.42,
        Color32::from_rgba_unmultiplied(238, 92, 84, 70),
    );
    painter.circle_filled(
        egui::pos2(rect.left() + rect.width() * 0.72, split - 40.0) - shift * 0.6,
        rect.height() * 0.36,
        Color32::from_rgba_unmultiplied(126, 84, 222, 80),
    );
    painter.circle_filled(
        egui::pos2(rect.left() + rect.width() * 0.52, split - 66.0) + shift * 0.4,
        rect.height() * 0.20,
        Color32::from_rgba_unmultiplied(255, 188, 96, 60),
    );
    // Light rows and cards on the page below the media band.
    let row_left = rect.left() + 16.0;
    let row_right = rect.right() - 16.0;
    for (index, color) in [
        Color32::from_rgb(74, 144, 226),
        Color32::from_rgb(238, 146, 74),
    ]
    .into_iter()
    .enumerate()
    {
        let y = split + 14.0 + index as f32 * 32.0 + 4.0 * pan.y;
        let row = Rect::from_min_max(egui::pos2(row_left, y), egui::pos2(row_right, y + 26.0));
        painter.rect_filled(row, 10.0, Color32::WHITE);
        painter.circle_filled(egui::pos2(row.left() + 16.0, row.center().y), 8.0, color);
        let text_left = row.left() + 32.0;
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(text_left, row.center().y - 5.0),
                egui::pos2(text_left + row.width() * 0.34, row.center().y - 1.0),
            ),
            2.0,
            Color32::from_rgb(168, 174, 184),
        );
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(text_left, row.center().y + 2.0),
                egui::pos2(text_left + row.width() * 0.52, row.center().y + 5.0),
            ),
            1.5,
            Color32::from_rgb(214, 218, 226),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;

    #[test]
    fn a_glass_sample_resists_pulling_and_bounces_back_inside_the_artwork() {
        let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
            |ui, (motion, artwork, sample)| {
                let (rect, stage) =
                    ui.allocate_exact_size(egui::vec2(280.0, 164.0), egui::Sense::hover());
                *artwork = rect;
                *sample = motion
                    .sample(
                        ui,
                        &stage,
                        egui::vec2(160.0, 62.0),
                        "Glass sample",
                        &Theme::light(),
                    )
                    .0;
            },
            (SampleMotion::default(), Rect::NOTHING, Rect::NOTHING),
        );
        harness
            .ctx
            .all_styles_mut(|style| style.animation_time = 0.2);
        harness.run_steps(2);
        let center = harness.state().2.center();
        harness.drag_at(center);
        let mut previous = 0.0;
        let mut step = f32::INFINITY;
        for distance in [40.0, 80.0, 120.0] {
            harness.event(egui::Event::PointerMoved(
                center + egui::vec2(distance, 0.0),
            ));
            harness.run_steps(2);
            let (_, artwork, sample) = harness.state();
            let travel = sample.center().x - center.x;
            assert!(travel > previous && travel - previous < step);
            assert!(artwork.contains_rect(*sample));
            step = travel - previous;
            previous = travel;
        }
        harness.event(egui::Event::PointerButton {
            pos: center + egui::vec2(120.0, 0.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        let mut bounced = false;
        for _ in 0..70 {
            harness.step();
            bounced |= harness.state().2.center().x < center.x - 0.25;
        }
        assert!(bounced);
        assert!(harness.state().2.center().distance(center) < 0.1);
    }

    #[test]
    fn bottom_bar_is_the_default_glass_sample() {
        assert_eq!(SampleKind::default(), SampleKind::BottomBar);
        assert_eq!(SampleKind::ALL[0], SampleKind::BottomBar);
        assert_eq!(SampleKind::BottomBar.label(), "Bottom bar");
        let stage = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(640.0, 188.0));
        assert_eq!(
            SampleKind::BottomBar.geometry(stage),
            (egui::vec2(300.0, 64.0), 32)
        );
    }
}
