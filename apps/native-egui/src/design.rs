use eframe::egui::{self, Color32, RichText, Stroke};

// A darker system-blue variant keeps white button text above 4.5:1.
pub const BLUE: Color32 = Color32::from_rgb(0, 100, 215);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Share,
    Activity,
    Settings,
    Tools,
}
impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Self::Share => "Share",
            Self::Activity => "Activity",
            Self::Settings => "Settings",
            Self::Tools => "Tools",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Self::Share => Icon::Share,
            Self::Activity => Icon::Activity,
            Self::Settings => Icon::Settings,
            Self::Tools => Icon::Tools,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Icon {
    Share,
    Activity,
    Settings,
    Tools,
    Folder,
    Files,
    Browser,
    Clipboard,
    Qr,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub background: Color32,
    pub surface: Color32,
    pub sidebar: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub separator: Color32,
    pub accent: Color32,
    pub error: Color32,
}
impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                background: Color32::from_rgb(22, 22, 24),
                surface: Color32::from_rgb(36, 36, 38),
                sidebar: Color32::from_rgb(29, 29, 31),
                text: Color32::from_rgb(245, 245, 247),
                secondary: Color32::from_rgb(174, 174, 178),
                separator: Color32::from_rgb(63, 63, 66),
                accent: Color32::from_rgb(100, 181, 255),
                error: Color32::from_rgb(255, 105, 97),
            }
        } else {
            Self {
                background: Color32::from_rgb(242, 242, 247),
                surface: Color32::WHITE,
                sidebar: Color32::from_rgb(235, 235, 240),
                text: Color32::from_rgb(28, 28, 30),
                secondary: Color32::from_rgb(99, 99, 102),
                separator: Color32::from_rgb(218, 218, 223),
                accent: Color32::from_rgb(0, 100, 215),
                error: Color32::from_rgb(194, 36, 36),
            }
        }
    }
}

pub fn configure(ctx: &egui::Context, dark: bool, mobile: bool, reduce_motion: bool) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique("reduce-motion"), reduce_motion));
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    let p = Palette::new(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.override_text_color = Some(p.text);
    visuals.panel_fill = p.background;
    visuals.window_fill = p.surface;
    visuals.extreme_bg_color = p.surface;
    visuals.faint_bg_color = p.sidebar;
    visuals.hyperlink_color = p.accent;
    visuals.selection.bg_fill = if dark {
        Color32::from_rgb(36, 75, 115)
    } else {
        Color32::from_rgb(211, 230, 252)
    };
    visuals.selection.stroke.color = p.text;
    visuals.window_corner_radius = egui::CornerRadius::same(16);
    visuals.window_stroke = Stroke::new(0.5, p.separator);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
    ] {
        widget.corner_radius = egui::CornerRadius::same(8);
        widget.bg_stroke = Stroke::NONE;
        widget.fg_stroke.color = p.text;
    }
    visuals.widgets.inactive.weak_bg_fill = p.sidebar;
    visuals.widgets.inactive.bg_fill = p.sidebar;
    visuals.widgets.hovered.weak_bg_fill = if dark {
        Color32::from_gray(60)
    } else {
        Color32::from_gray(225)
    };
    ctx.set_visuals(visuals);
    ctx.style_mut_of(
        if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        },
        |style| {
            let body = if mobile { 17. } else { 14. };
            for kind in [egui::TextStyle::Body, egui::TextStyle::Button] {
                style
                    .text_styles
                    .insert(kind, egui::FontId::proportional(body));
            }
            style.text_styles.insert(
                egui::TextStyle::Small,
                egui::FontId::proportional(if mobile { 13. } else { 12. }),
            );
            style.text_styles.insert(
                egui::TextStyle::Heading,
                egui::FontId::proportional(if mobile { 28. } else { 24. }),
            );
            style.spacing.item_spacing = egui::vec2(8., 8.);
            style.spacing.button_padding = egui::vec2(12., 6.);
            style.spacing.interact_size.y = if mobile { 44. } else { 32. };
            style.spacing.combo_height = 240.;
            style.animation_time = if reduce_motion { 0. } else { 0.16 };
        },
    );
}

pub fn group<R>(ui: &mut egui::Ui, p: Palette, contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.surface)
        .corner_radius(12)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            contents(ui)
        })
        .inner
}
pub fn section(ui: &mut egui::Ui, label: &str, p: Palette) {
    ui.add_space(8.);
    ui.label(RichText::new(label).size(13.).color(p.secondary));
    ui.add_space(2.);
}
pub fn separator(ui: &mut egui::Ui, p: Palette) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.), egui::Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(0.5, p.separator),
    );
}
pub fn action(ui: &mut egui::Ui, label: &str, primary: bool, danger: bool) -> egui::Response {
    let color = if danger {
        Color32::from_rgb(204, 45, 45)
    } else {
        BLUE
    };
    let mut button = egui::Button::new(if primary {
        RichText::new(label).color(Color32::WHITE).strong()
    } else {
        RichText::new(label)
    });
    if primary {
        button = button.fill(color);
    }
    ui.add(button)
}

pub fn symbol(painter: &egui::Painter, rect: egui::Rect, icon: Icon, color: Color32) {
    let stroke = Stroke::new(1.6, color);
    let r = rect.shrink(2.);
    let at = |x: f32, y: f32| r.min + egui::vec2(x * r.width(), y * r.height());
    let line = |points: &[(f32, f32)]| {
        painter.add(egui::Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ))
    };
    match icon {
        Icon::Browser => {
            painter.circle_stroke(r.center(), r.width() * 0.46, stroke);
            painter.add(egui::Shape::ellipse_stroke(
                r.center(),
                egui::vec2(r.width() * 0.2, r.height() * 0.46),
                stroke,
            ));
            line(&[(0.06, 0.5), (0.94, 0.5)]);
        }
        Icon::Clipboard => {
            line(&[
                (0.3, 0.15),
                (0.15, 0.15),
                (0.15, 1.),
                (0.85, 1.),
                (0.85, 0.15),
                (0.7, 0.15),
            ]);
            line(&[
                (0.3, 0.05),
                (0.7, 0.05),
                (0.7, 0.3),
                (0.3, 0.3),
                (0.3, 0.05),
            ]);
        }
        Icon::Qr => {
            for (x, y) in [(0., 0.), (0.6, 0.), (0., 0.6)] {
                line(&[
                    (x, y),
                    (x + 0.35, y),
                    (x + 0.35, y + 0.35),
                    (x, y + 0.35),
                    (x, y),
                ]);
            }
            line(&[(0.6, 0.6), (0.8, 0.6), (0.8, 0.8), (1., 0.8), (1., 1.)]);
            line(&[(0.6, 0.8), (0.6, 1.), (0.8, 1.)]);
        }
        Icon::Folder => {
            line(&[
                (0., 0.25),
                (0., 0.95),
                (1., 0.95),
                (1., 0.25),
                (0.5, 0.25),
                (0.4, 0.1),
                (0., 0.1),
                (0., 0.25),
            ]);
        }
        Icon::Files => {
            line(&[
                (0.15, 0.),
                (0.65, 0.),
                (0.9, 0.25),
                (0.9, 1.),
                (0.15, 1.),
                (0.15, 0.),
            ]);
            line(&[(0.65, 0.), (0.65, 0.25), (0.9, 0.25)]);
        }
        Icon::Share => {
            line(&[(0.5, 0.65), (0.5, 0.), (0.25, 0.25)]);
            line(&[(0.5, 0.), (0.75, 0.25)]);
            line(&[(0.15, 0.45), (0.15, 1.), (0.85, 1.), (0.85, 0.45)]);
        }
        Icon::Activity => {
            line(&[
                (0., 0.55),
                (0.2, 0.55),
                (0.35, 0.2),
                (0.55, 0.85),
                (0.7, 0.45),
                (1., 0.45),
            ]);
        }
        Icon::Settings => {
            painter.circle_stroke(r.center(), r.width() * 0.3, stroke);
            painter.circle_stroke(r.center(), r.width() * 0.1, stroke);
            for i in 0..8 {
                let v = egui::Vec2::angled(i as f32 * std::f32::consts::TAU / 8.);
                painter.line_segment(
                    [
                        r.center() + v * r.width() * 0.32,
                        r.center() + v * r.width() * 0.47,
                    ],
                    stroke,
                );
            }
        }
        Icon::Tools => {
            line(&[(0.15, 0.15), (0.15, 0.95), (0.85, 0.95), (0.85, 0.15)]);
            line(&[(0.35, 0.), (0.65, 0.), (0.65, 0.3), (0.35, 0.3), (0.35, 0.)]);
            line(&[(0.35, 0.5), (0.65, 0.5)]);
            line(&[(0.35, 0.7), (0.65, 0.7)]);
        }
    }
}
pub fn icon(ui: &mut egui::Ui, kind: Icon, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    symbol(ui.painter(), rect, kind, color);
}

pub fn icon_button(ui: &mut egui::Ui, kind: Icon, label: &str, p: Palette) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(
            ui.spacing().interact_size.y.max(36.),
            ui.spacing().interact_size.y.max(36.),
        ),
        egui::Sense::click(),
    );
    #[cfg(test)]
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::unique(label), rect));
    if response.clicked() {
        response.request_focus();
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    if response.hovered() {
        ui.painter().rect_filled(rect, 8., p.background);
    }
    symbol(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), egui::vec2(22., 22.)),
        kind,
        if ui.is_enabled() {
            p.accent
        } else {
            p.secondary
        },
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.),
            8.,
            Stroke::new(2., p.accent),
            egui::StrokeKind::Inside,
        );
    }
    response.on_hover_text(label)
}

pub fn navigation(
    ui: &mut egui::Ui,
    page: Page,
    selected: bool,
    p: Palette,
    mobile: bool,
) -> egui::Response {
    let label = super::tr(page.title());
    let height = if mobile { 56. } else { 38. };
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    if response.clicked() {
        response.request_focus();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    if !mobile && (selected || response.hovered()) {
        ui.painter().rect_filled(
            rect,
            8.,
            if selected {
                if p.background == Palette::new(false).background {
                    Color32::from_rgb(211, 230, 252)
                } else {
                    Color32::from_rgb(43, 64, 90)
                }
            } else {
                p.surface
            },
        );
    }
    let color = if selected { p.accent } else { p.secondary };
    let center = if mobile {
        egui::pos2(rect.center().x, rect.top() + 18.)
    } else {
        egui::pos2(rect.left() + 20., rect.center().y)
    };
    symbol(
        ui.painter(),
        egui::Rect::from_center_size(center, egui::vec2(23., 23.)),
        page.icon(),
        color,
    );
    ui.painter().text(
        if mobile {
            egui::pos2(rect.center().x, rect.top() + 43.)
        } else {
            egui::pos2(rect.left() + 40., rect.center().y)
        },
        if mobile {
            egui::Align2::CENTER_CENTER
        } else {
            egui::Align2::LEFT_CENTER
        },
        label,
        egui::FontId::proportional(if mobile { 11. } else { 14. }),
        if selected { p.accent } else { p.text },
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.),
            8.,
            Stroke::new(2., p.accent),
            egui::StrokeKind::Inside,
        );
    }
    response
}

pub fn switch(ui: &mut egui::Ui, value: &mut bool, label: &str, p: Palette) -> egui::Response {
    let size = egui::vec2(44., ui.spacing().interact_size.y.max(32.));
    let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
    #[cfg(test)]
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::unique(label), rect));
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
        response.request_focus();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *value, label)
    });
    let track = egui::Rect::from_center_size(rect.center(), egui::vec2(40., 20.));
    let reduced = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(egui::Id::unique("reduce-motion")))
        .unwrap_or(false);
    let position = ui.ctx().animate_bool_with_time_and_easing(
        response.id,
        *value,
        if reduced { 0. } else { 0.16 },
        egui::emath::easing::cubic_out,
    );
    let fill = if *value { p.accent } else { p.surface };
    ui.painter().rect_filled(
        track,
        10.,
        if ui.is_enabled() {
            fill
        } else {
            fill.gamma_multiply(0.35)
        },
    );
    if !*value {
        ui.painter().rect_stroke(
            track,
            10.,
            Stroke::new(1., p.secondary),
            egui::StrokeKind::Inside,
        );
    }
    ui.painter().circle_filled(
        egui::pos2(
            track.left() + 10. + (track.width() - 20.) * position,
            track.center().y,
        ),
        6.,
        if *value {
            if p.background == Palette::new(false).background {
                Color32::WHITE
            } else {
                p.background
            }
        } else {
            p.secondary
        },
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            8.,
            Stroke::new(2., p.accent),
            egui::StrokeKind::Inside,
        );
    }
    response
}

pub fn bytes(size: u64) -> String {
    let size = size as f64;
    for (unit, factor) in [
        ("TiB", 1099511627776.),
        ("GiB", 1073741824.),
        ("MiB", 1048576.),
        ("KiB", 1024.),
    ] {
        if size >= factor {
            return format!("{:.1} {unit}", size / factor);
        }
    }
    format!("{size:.0} B")
}
