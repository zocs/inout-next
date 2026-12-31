#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};
use share_host::{
    HostController, SessionCommand, SessionSnapshot, SharingPermissions, StartOptions,
};
#[cfg(not(target_os = "android"))]
use share_native_slint::folders;
#[cfg(not(target_os = "android"))]
use share_native_slint::preferences;
use share_native_slint::{
    bridge::{Bridge, BridgeUpdate},
    qr::Symbol,
    web,
};
use share_native_slint::{
    preferences::Preferences,
    presentation::{Access, Locale},
};
use std::{
    path::PathBuf,
    sync::{mpsc, Arc},
    time::Duration,
};
#[cfg(target_os = "android")]
mod android;

const ACCENT: Color32 = Color32::from_rgb(0, 103, 192);
mod i18n;
use i18n::text as tr;

struct App {
    #[cfg(not(target_os = "android"))]
    desktop_status: Option<share_native_slint::desktop_status::DesktopStatus>,
    #[cfg(not(target_os = "android"))]
    status_attempted: bool,
    bridge: Arc<Bridge>,
    updates: Arc<share_native_slint::updates::Latest<BridgeUpdate>>,
    state: Option<SessionSnapshot>,
    pending: Option<u64>,
    folder: String,
    key: String,
    permissions: SharingPermissions,
    tools: bool,
    tools_page: bool,
    shared_draft: String,
    shared_revision: Option<u64>,
    port: u16,
    settings: bool,
    dark: bool,
    appearance: i32,
    close_to_background: bool,
    primary: String,
    qr: Option<String>,
    picker: Option<mpsc::Receiver<Option<Vec<PathBuf>>>>,
    selected_files: Vec<PathBuf>,
    picking_files: bool,
    error: Option<String>,
    product: serde_json::Value,
    common_folders: Vec<(String, PathBuf)>,
    preference_path: Option<PathBuf>,
    saved_preferences: Preferences,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let product: serde_json::Value =
            serde_json::from_str(include_str!("../../../product.json")).expect("product metadata");
        #[cfg(target_os = "android")]
        let preference_path = android::settings_path();
        #[cfg(not(target_os = "android"))]
        let preference_path = preferences::location(
            product["application_id"]
                .as_str()
                .expect("application identity"),
        )
        .map(|path| path.with_file_name("native-egui-preferences.conf"));
        let saved = preference_path
            .as_deref()
            .map(Preferences::load)
            .unwrap_or_default();
        i18n::set_language(
            saved
                .locale
                .map(|locale| locale.index() as usize)
                .unwrap_or(0),
        );
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        let mut fonts = fontique::Collection::new(fontique::CollectionOptions {
            shared: false,
            system_fonts: true,
        });
        let mut cache = fontique::SourceCache::new(fontique::SourceCacheOptions::default());
        let mut query = fonts.query(&mut cache);
        query.set_families([
            fontique::QueryFamily::Generic(fontique::GenericFamily::SystemUi),
            fontique::QueryFamily::Generic(fontique::GenericFamily::SansSerif),
        ]);
        let mut face = None;
        query.matches_with(|font| {
            face = Some(font.clone());
            fontique::QueryStatus::Stop
        });
        if let Some(face) = face {
            let (blob, _) = face.blob.into_raw_parts();
            cc.egui_ctx.add_font(egui::FontInsert {
                name: "native-system-ui".into(),
                data: egui::FontData::from_blob(blob, face.index),
                families: vec![egui::InsertFontFamily {
                    family: egui::FontFamily::Proportional,
                    priority: egui::FontPriority::Highest,
                }],
            });
        }
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            cc.egui_ctx.style_mut_of(theme, |style| {
                let body = if cfg!(target_os = "android") {
                    17.0
                } else {
                    14.0
                };
                style
                    .text_styles
                    .insert(egui::TextStyle::Body, egui::FontId::proportional(body));
                style
                    .text_styles
                    .insert(egui::TextStyle::Button, egui::FontId::proportional(body));
                style
                    .text_styles
                    .insert(egui::TextStyle::Heading, egui::FontId::proportional(20.0));
            });
        }
        let updates = Arc::new(share_native_slint::updates::Latest::default());
        let sink_updates = updates.clone();
        let context = cc.egui_ctx.clone();
        let host = HostController::new_embedded(
            web::bundle().expect("Build the browser export before the native trial"),
        )
        .with_live_permissions();
        #[cfg(target_os = "android")]
        let bridge = android::bridge(host, sink_updates, context);
        #[cfg(not(target_os = "android"))]
        let bridge = Arc::new(
            Bridge::spawn(host, move |update| {
                sink_updates.push(update);
                context.request_repaint();
            })
            .expect("Start the bounded host worker"),
        );
        #[cfg(not(target_os = "android"))]
        let common_folders = folders::detect()
            .into_iter()
            .map(|(kind, path)| (format!("{kind:?}"), path))
            .collect::<Vec<_>>();
        #[cfg(target_os = "android")]
        let common_folders = android::common_folders();
        #[cfg(not(target_os = "android"))]
        let folder = common_folders
            .iter()
            .find(|(kind, _)| kind == "Downloads")
            .map(|(_, path)| path.to_string_lossy().into_owned())
            .unwrap_or_default();
        #[cfg(target_os = "android")]
        let folder = android::initial_folder();
        let folder = if saved.folder.is_empty() {
            folder
        } else {
            saved.folder.clone()
        };
        Self {
            #[cfg(not(target_os = "android"))]
            desktop_status: None,
            #[cfg(not(target_os = "android"))]
            status_attempted: false,
            bridge,
            updates,
            state: None,
            pending: None,
            folder,
            key: String::new(),
            permissions: saved.permissions.unwrap_or_default(),
            tools: false,
            tools_page: false,
            shared_draft: String::new(),
            shared_revision: None,
            port: saved.port.parse().unwrap_or(7100),
            settings: false,
            dark: saved.appearance == 2,
            appearance: saved.appearance,
            close_to_background: saved.close_to_background,
            primary: String::new(),
            qr: None,
            picker: None,
            selected_files: Vec::new(),
            picking_files: false,
            error: None,
            product,
            common_folders,
            preference_path,
            saved_preferences: saved,
        }
    }

    fn send(&mut self, command: SessionCommand) {
        self.save_preferences();
        match self.bridge.handle().send(command) {
            Ok(id) => {
                self.pending = Some(id);
                self.error = None;
            }
            Err(_) => self.error = Some("The service is busy. Try again.".into()),
        }
    }

    fn save_preferences(&mut self) {
        let desired = Preferences {
            locale: Some(match i18n::language() {
                1 => Locale::Simplified,
                2 => Locale::Traditional,
                _ => Locale::English,
            }),
            accent: 2,
            appearance: self.appearance,
            folder: self.folder.clone(),
            port: self.port.to_string(),
            network: true,
            access: Access::ReadOnly,
            permissions: Some(self.permissions),
            close_to_background: self.close_to_background,
        };
        if desired != self.saved_preferences {
            if let Some(path) = &self.preference_path {
                if desired.save(path).is_err() {
                    self.error = Some("Settings could not be saved.".into());
                    return;
                }
            }
            self.saved_preferences = desired;
        }
    }

    fn poll(&mut self) {
        #[cfg(target_os = "android")]
        if let Some(folder) = android::take_folder() {
            self.folder = folder;
            self.selected_files.clear();
        }
        #[cfg(target_os = "android")]
        {
            if let Some(text) = android::take_edit("takeText") {
                self.shared_draft = text;
            }
            if let Some(port) = android::take_edit("takePort") {
                match port.parse::<u16>() {
                    Ok(port) if port >= 1024 => self.port = port,
                    _ => self.error = Some("Choose a port from 1024 to 65535.".into()),
                }
            }
            if let Some(key) = android::take_edit("takeKey") {
                self.key = key;
            }
            if let Some(files) = android::take_files() {
                self.selected_files = files;
            }
        }
        if let Some(update) = self.updates.take() {
            if self
                .pending
                .is_some_and(|id| update.completed_command >= id)
            {
                self.pending = None;
            }
            self.state = Some(update.snapshot);
        }
        if let Some(state) = &self.state {
            if let Some(text) = &state.shared_text {
                if self.shared_revision.is_none() {
                    self.shared_draft = text.text.clone();
                    self.shared_revision = Some(text.revision);
                }
            } else {
                self.tools_page = false;
                self.shared_revision = None;
                self.shared_draft.clear();
            }
        }
        if let Some(picker) = &self.picker {
            match picker.try_recv() {
                Ok(path) => {
                    if let Some(path) = path {
                        if self.picking_files {
                            self.selected_files = path;
                        } else if let Some(path) = path.first() {
                            self.folder = path.to_string_lossy().into_owned();
                            self.selected_files.clear();
                        }
                    }
                    self.picker = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.picker = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn choose_folder(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "android")]
        {
            if let Err(error) = android::choose_folder() {
                self.error = Some(error);
            }
            let _ = ctx;
        }
        #[cfg(not(target_os = "android"))]
        {
            self.picking_files = false;
            let (sender, receiver) = mpsc::channel();
            let ctx = ctx.clone();
            self.picker = Some(receiver);
            std::thread::spawn(move || {
                let path = rfd::FileDialog::new()
                    .set_title("Choose folder")
                    .pick_folder()
                    .map(|path| vec![path]);
                let _ = sender.send(path);
                ctx.request_repaint();
            });
        }
    }

    fn choose_files(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "android")]
        {
            if let Err(error) = android::choose_files() {
                self.error = Some(error);
            }
            let _ = ctx;
        }
        #[cfg(not(target_os = "android"))]
        {
            let (sender, receiver) = mpsc::channel();
            let context = ctx.clone();
            self.picker = Some(receiver);
            self.picking_files = true;
            std::thread::spawn(move || {
                let _ = sender.send(rfd::FileDialog::new().pick_files());
                context.request_repaint();
            });
        }
    }

    fn files_mode(&self) -> bool {
        !self.selected_files.is_empty()
            || self
                .state
                .as_ref()
                .is_some_and(|state| state.host.running && !state.host.selected_files.is_empty())
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        let running = self.state.as_ref().is_some_and(|state| state.host.running);
        let busy = self.pending.is_some() || self.picker.is_some();
        ui.heading(tr("Share files"));
        ui.add_space(16.0);
        ui.label(tr("Folder"));
        if running {
            if let Some(state) = &self.state {
                if state.host.selected_files.is_empty() {
                    ui.label(&self.folder);
                } else {
                    for name in &state.host.selected_files {
                        ui.label(name);
                    }
                }
            }
        } else {
            ui.add_enabled_ui(!busy, |ui| {
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut self.folder)
                            .interactive(!cfg!(target_os = "android"))
                            .desired_width(f32::INFINITY),
                    )
                    .changed()
                {
                    self.selected_files.clear();
                }
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("Choose folder")).clicked() {
                        self.choose_folder(ui.ctx());
                    }
                    if ui.button(tr("Choose files")).clicked() {
                        self.choose_files(ui.ctx());
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    for (kind, path) in &self.common_folders {
                        let label = match kind.as_str() {
                            "Downloads" => tr("Downloads"),
                            "Pictures" => tr("Pictures"),
                            "Documents" => tr("Documents"),
                            _ => kind.as_str(),
                        };
                        if ui.button(label).clicked() {
                            self.folder = path.to_string_lossy().into_owned();
                            self.selected_files.clear();
                        }
                    }
                });
                if !self.selected_files.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!(
                            "{} {}",
                            self.selected_files.len(),
                            tr("files selected (read-only)")
                        ));
                        if ui.button(tr("Clear")).clicked() {
                            self.selected_files.clear();
                        }
                    });
                }
            });
        }
        ui.add_space(18.0);
        if running && self.files_mode() {
            ui.label(tr("Read-only"));
        } else if running {
            egui::CollapsingHeader::new(tr("Access"))
                .show(ui, |ui| self.access_settings(ui, busy, running));
        } else {
            ui.heading(tr("Access"));
            self.access_settings(ui, busy, running);
        }
        if !running {
            ui.add_enabled_ui(!busy, |ui| {
                ui.checkbox(&mut self.tools, tr("Enable tools"));
            });
        }
        let label = if busy {
            "Working…"
        } else if running {
            "Stop sharing"
        } else {
            "Start sharing"
        };
        if ui
            .add_enabled(
                !busy,
                egui::Button::new(RichText::new(tr(label)).color(Color32::WHITE))
                    .fill(if running {
                        Color32::from_rgb(164, 38, 44)
                    } else {
                        ACCENT
                    })
                    .min_size(egui::vec2(160.0, 36.0)),
            )
            .clicked()
        {
            if running {
                self.send(SessionCommand::RequestStop);
            } else {
                #[cfg(target_os = "android")]
                if let Err(error) = android::check_start(&self.folder) {
                    self.error = Some(error);
                    return;
                }
                let options = StartOptions {
                    network: true,
                    port: self.port,
                    key: (!self.key.is_empty()).then(|| self.key.clone()),
                    tools: self.tools,
                    ..Default::default()
                };
                if !self.selected_files.is_empty() {
                    self.send(SessionCommand::StartWithFiles {
                        files: self.selected_files.clone(),
                        options,
                    });
                } else {
                    self.send(SessionCommand::StartWithPermissions {
                        root: PathBuf::from(&self.folder),
                        options,
                        permissions: self.permissions,
                    });
                }
            }
        }
        if let Some(problem) = self.state.as_ref().and_then(|s| s.problem.as_ref()) {
            ui.colored_label(error_color(self.dark), &problem.detail);
        }
        if let Some(error) = &self.error {
            ui.colored_label(error_color(self.dark), error);
        }
        if running {
            self.connections(ui);
        }
        self.receipts(ui);
        if let Some(state) = &self.state {
            if !state.access.is_empty() {
                egui::CollapsingHeader::new(tr("Access records")).show(ui, |ui| {
                    for record in state.access.iter().rev().take(30) {
                        ui.label(format!(
                            "{}  {}  {}  {}",
                            record.peer.as_deref().unwrap_or("—"),
                            record.method,
                            record.route,
                            record.status
                        ));
                    }
                });
            }
        }
    }

    fn access_settings(&mut self, ui: &mut egui::Ui, busy: bool, running: bool) {
        ui.add_enabled_ui(!busy, |ui| {
            if !self.files_mode() {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut self.permissions.upload, tr("Upload"));
                    ui.checkbox(&mut self.permissions.manage, tr("Manage"));
                    ui.checkbox(&mut self.permissions.rename, tr("Rename"));
                    ui.checkbox(&mut self.permissions.delete, tr("Delete"));
                });
            }
            if self.permissions.delete && !self.files_mode() {
                ui.label(tr("Deletion requires a configured access key."));
            }
            if running && !self.files_mode() {
                if let Some(policy) = self.state.as_ref().and_then(|s| s.policy.clone()) {
                    let changed = policy.permissions.upload != self.permissions.upload
                        || policy.permissions.manage != self.permissions.manage
                        || policy.permissions.rename != self.permissions.rename
                        || policy.permissions.delete != self.permissions.delete;
                    if ui
                        .add_enabled(changed, egui::Button::new(tr("Apply permissions")))
                        .clicked()
                    {
                        self.send(SessionCommand::UpdatePermissions {
                            expected_revision: policy.revision,
                            permissions: self.permissions,
                        });
                    }
                }
            } else if !running {
                ui.horizontal(|ui| {
                    ui.label(tr("Access key"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.key)
                            .interactive(!cfg!(target_os = "android"))
                            .password(true)
                            .hint_text(tr("Optional"))
                            .desired_width(220.0),
                    );
                    #[cfg(target_os = "android")]
                    if ui.button(tr("Edit")).clicked() {
                        android::edit_key(&self.key);
                    }
                });
            }
        });
        ui.add_space(18.0);
    }

    fn connections(&mut self, ui: &mut egui::Ui) {
        let endpoints = self
            .state
            .as_ref()
            .map(|s| s.endpoints.clone())
            .unwrap_or_default();
        if !endpoints.iter().any(|e| e.url == self.primary) {
            self.primary = endpoints.first().map(|e| e.url.clone()).unwrap_or_default();
        }
        ui.add_space(22.0);
        ui.separator();
        ui.add_space(14.0);
        ui.heading(tr("Connect a device"));
        let primary = self.primary.clone();
        if let Some(endpoint) = endpoints.iter().find(|e| e.url == primary) {
            ui.horizontal_wrapped(|ui| {
                ui.hyperlink(&endpoint.url);
                if ui.button(tr("Copy")).clicked() {
                    ui.ctx().copy_text(endpoint.url.clone());
                }
                if ui.button(tr("QR code")).clicked() {
                    self.qr = Some(endpoint.url.clone());
                }
            });
            draw_qr(ui, &endpoint.url, 160.0);
            if let Some(port) = self
                .state
                .as_ref()
                .and_then(|s| s.host.active_settings.as_ref())
                .filter(|s| s.tools)
                .and_then(|s| s.tools_port)
            {
                if let Some((host, _)) = endpoint.url.rsplit_once(':') {
                    ui.horizontal(|ui| {
                        if ui.button(tr("Tools")).clicked() {
                            self.tools_page = true;
                            self.settings = false;
                        }
                        ui.hyperlink_to(
                            tr("Open in browser"),
                            format!("{host}:{port}/?view=tools"),
                        );
                    });
                }
            }
        }
        egui::CollapsingHeader::new(format!(
            "Other addresses ({})",
            endpoints.len().saturating_sub(1)
        ))
        .show(ui, |ui| {
            for endpoint in endpoints.iter().filter(|e| e.url != primary) {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("Prefer")).clicked() {
                        self.primary = endpoint.url.clone();
                    }
                    ui.hyperlink(&endpoint.url);
                    if ui.button(tr("QR code")).clicked() {
                        self.qr = Some(endpoint.url.clone());
                    }
                });
            }
        });
    }

    fn receipts(&self, ui: &mut egui::Ui) {
        let Some(state) = &self.state else {
            return;
        };
        if state.transfers.records.is_empty() {
            return;
        }
        ui.add_space(16.0);
        ui.heading(tr("Transfers"));
        for record in state.transfers.records.iter().rev().take(20) {
            ui.horizontal_wrapped(|ui| {
                ui.label(&record.path);
                ui.label(format!("{:?} · {} bytes", record.state, record.bytes));
            });
        }
    }
}

#[cfg(target_os = "android")]
fn mobile_tab(
    ui: &mut egui::Ui,
    label: &str,
    selected: bool,
    settings: bool,
    width: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 56.0), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    let color = if selected {
        if ui.visuals().dark_mode {
            Color32::from_rgb(100, 180, 255)
        } else {
            ACCENT
        }
    } else if ui.visuals().dark_mode {
        Color32::from_rgb(171, 171, 176)
    } else {
        Color32::from_rgb(99, 99, 102)
    };
    let center = egui::pos2(rect.center().x, rect.top() + 18.0);
    let stroke = egui::Stroke::new(1.7, color);
    if settings {
        ui.painter().circle_stroke(center, 7.0, stroke);
        ui.painter().circle_stroke(center, 2.5, stroke);
        for index in 0..8 {
            let angle = index as f32 * std::f32::consts::TAU / 8.0;
            let direction = egui::vec2(angle.cos(), angle.sin());
            ui.painter().line_segment(
                [center + direction * 7.0, center + direction * 10.0],
                stroke,
            );
        }
    } else {
        let points = [
            (-10.0, 0.0),
            (0.0, -9.0),
            (10.0, 0.0),
            (8.0, 0.0),
            (8.0, 10.0),
            (3.0, 10.0),
            (3.0, 4.0),
            (-3.0, 4.0),
            (-3.0, 10.0),
            (-8.0, 10.0),
            (-8.0, 0.0),
            (-10.0, 0.0),
        ];
        for pair in points.array_windows::<2>() {
            ui.painter().line_segment(
                [
                    center + egui::vec2(pair[0].0, pair[0].1),
                    center + egui::vec2(pair[1].0, pair[1].1),
                ],
                stroke,
            );
        }
    }
    ui.painter().text(
        egui::pos2(rect.center().x, rect.top() + 43.0),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(11.0),
        color,
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            8.0,
            egui::Stroke::new(1.0, ACCENT),
            egui::StrokeKind::Inside,
        );
    }
    response
}

fn navigation_label(label: &str, selected: bool, dark: bool) -> RichText {
    RichText::new(label).color(if selected || dark {
        Color32::WHITE
    } else {
        Color32::from_rgb(36, 36, 36)
    })
}
fn error_color(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(255, 180, 171)
    } else {
        Color32::from_rgb(164, 38, 44)
    }
}

fn draw_qr(ui: &mut egui::Ui, url: &str, width: f32) {
    let Some(symbol) = Symbol::encode(url) else {
        ui.label("QR unavailable. Copy the address.");
        return;
    };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, width), egui::Sense::hover());
    let step = width / (symbol.size() + 8) as f32;
    ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
    for y in 0..symbol.size() {
        for x in 0..symbol.size() {
            if symbol.is_dark(x, y) {
                let origin = rect.min + egui::vec2((x + 4) as f32 * step, (y + 4) as f32 * step);
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(origin, egui::vec2(step, step)),
                    0.0,
                    Color32::BLACK,
                );
            }
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll();
        #[cfg(not(target_os = "android"))]
        {
            if !self.status_attempted {
                self.status_attempted = true;
                let wake_context = ctx.clone();
                self.desktop_status = share_native_slint::desktop_status::DesktopStatus::new(
                    self.product["name"].as_str().unwrap_or("inout"),
                    move || {
                        wake_context.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                        wake_context.request_repaint();
                    },
                )
                .ok();
            }
            let mut actions = Vec::new();
            if let Some(status) = &mut self.desktop_status {
                let address = self
                    .state
                    .as_ref()
                    .filter(|s| s.host.running)
                    .and_then(|s| s.endpoints.first())
                    .map(|e| e.url.as_str());
                status.update(address);
                actions = status.poll();
            }
            for action in actions {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                match action {
                    share_native_slint::desktop_status::Action::Open => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus)
                    }
                    share_native_slint::desktop_status::Action::Stop if self.pending.is_none() => {
                        self.settings = false;
                        self.tools_page = false;
                        self.send(SessionCommand::RequestStop);
                    }
                    share_native_slint::desktop_status::Action::Quit if self.pending.is_none() => {
                        self.send(SessionCommand::RequestClose)
                    }
                    _ => {}
                }
            }
        }
        let exiting = self.state.as_ref().is_some_and(|s| s.exit_ready);
        if !exiting && ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            #[cfg(not(target_os = "android"))]
            if self.close_to_background
                && self.desktop_status.is_some()
                && self.state.as_ref().is_none_or(|s| s.confirmation.is_none())
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                return;
            }
            if self.pending.is_none() {
                self.send(SessionCommand::RequestClose);
            }
        }
        if exiting {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.dark = self.appearance == 2
            || self.appearance == 0 && ui.ctx().system_theme() == Some(egui::Theme::Dark);
        #[cfg(target_os = "android")]
        {
            if self.appearance == 0 {
                self.dark =
                    android::call_text("systemAppearance", None).ok().as_deref() == Some("dark");
            }
            let _ = android::call_text(
                "setAppearance",
                Some(if self.dark { "dark" } else { "light" }),
            );
        }
        let fill = if self.dark {
            Color32::from_rgb(32, 32, 32)
        } else {
            Color32::from_rgb(242, 242, 247)
        };
        ui.painter().rect_filled(ui.max_rect(), 0.0, fill);
        egui::Frame::new()
            .fill(fill)
            .inner_margin(if cfg!(target_os = "android") {
                16.0
            } else {
                24.0
            })
            .show(ui, |ui| self.render(ui));
    }
}

impl App {
    fn render(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.selection.bg_fill = ACCENT;
        for widget in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            widget.corner_radius =
                egui::CornerRadius::same(if cfg!(target_os = "android") { 10 } else { 6 });
        }
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(
            0.5,
            if self.dark {
                Color32::from_gray(70)
            } else {
                Color32::from_gray(208)
            },
        );
        visuals.widgets.inactive.weak_bg_fill = if self.dark {
            Color32::from_gray(44)
        } else {
            Color32::WHITE
        };
        visuals.selection.stroke.color = Color32::WHITE;
        visuals.override_text_color = Some(if self.dark {
            Color32::from_rgb(245, 245, 245)
        } else {
            Color32::from_rgb(36, 36, 36)
        });
        visuals.panel_fill = if self.dark {
            Color32::from_rgb(32, 32, 32)
        } else {
            Color32::from_rgb(242, 242, 247)
        };
        ctx.set_visuals(visuals.clone());
        *ui.visuals_mut() = visuals;
        ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
        ui.spacing_mut().button_padding = egui::vec2(12.0, 8.0);
        if cfg!(target_os = "android") {
            ui.spacing_mut().interact_size.y = 44.0;
        }
        let home_label = navigation_label(tr("Home"), !self.settings, self.dark);
        let settings_label = navigation_label(tr("Settings"), self.settings, self.dark);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.product["name"].as_str().unwrap_or("inout"))
                    .size(22.0)
                    .strong(),
            );
            ui.add_space(22.0);
            #[cfg(not(target_os = "android"))]
            if self.desktop_status.is_some() && ui.button(tr("Background")).clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            if !cfg!(target_os = "android") {
                if ui
                    .selectable_value(&mut self.settings, false, home_label.clone())
                    .clicked()
                {
                    self.tools_page = false;
                }
                if ui
                    .selectable_value(&mut self.settings, true, settings_label.clone())
                    .clicked()
                {
                    self.tools_page = false;
                }
            }
        });
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(16.0);
        egui::ScrollArea::vertical()
            .max_height(
                (ui.available_height()
                    - if cfg!(target_os = "android") {
                        96.0
                    } else {
                        0.0
                    })
                .max(100.0),
            )
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self
                    .state
                    .as_ref()
                    .is_some_and(|s| s.confirmation.is_some())
                {
                    ui.disable();
                }
                if self.tools_page {
                    self.tools_ui(ui);
                } else if self.settings {
                    ui.heading(tr("Settings"));
                    ui.add_space(16.0);
                    egui::ComboBox::from_label(tr("Theme"))
                        .selected_text(tr(
                            ["System", "Light", "Dark"][self.appearance.clamp(0, 2) as usize]
                        ))
                        .show_ui(ui, |ui| {
                            for (index, label) in ["System", "Light", "Dark"].iter().enumerate() {
                                ui.selectable_value(&mut self.appearance, index as i32, tr(label));
                            }
                        });
                    #[cfg(not(target_os = "android"))]
                    ui.add_enabled(
                        self.desktop_status.is_some(),
                        egui::Checkbox::new(
                            &mut self.close_to_background,
                            tr("Close to background"),
                        ),
                    );
                    let mut language = i18n::language();
                    egui::ComboBox::from_label(tr("Language"))
                        .selected_text(["English", "简体中文", "繁體中文"][language])
                        .show_ui(ui, |ui| {
                            for (index, label) in
                                ["English", "简体中文", "繁體中文"].iter().enumerate()
                            {
                                ui.selectable_value(&mut language, index, *label);
                            }
                        });
                    i18n::set_language(language);
                    self.save_preferences();
                    ui.add_enabled_ui(
                        !self.state.as_ref().is_some_and(|s| s.host.running)
                            && self.pending.is_none(),
                        |ui| {
                            ui.horizontal(|ui| {
                                ui.label(tr("File port"));
                                #[cfg(not(target_os = "android"))]
                                ui.add(egui::DragValue::new(&mut self.port).range(1024..=65535));
                                #[cfg(target_os = "android")]
                                if ui.button(self.port.to_string()).clicked() {
                                    if let Err(error) =
                                        android::call_text("editPort", Some(&self.port.to_string()))
                                    {
                                        self.error = Some(error);
                                    }
                                }
                            });
                        },
                    );
                    ui.add_space(24.0);
                    ui.heading(tr("About"));
                    ui.label(tr("A friendlier file transfer tool you control."));
                } else {
                    self.home(ui);
                }
            });
        #[cfg(target_os = "android")]
        {
            ui.separator();
            ui.add_enabled_ui(
                self.state.as_ref().is_none_or(|s| s.confirmation.is_none()),
                |ui| {
                    let bar = egui::Rect::from_min_size(
                        egui::pos2(ui.max_rect().left() - 16.0, ui.cursor().top()),
                        egui::vec2(ui.available_width() + 32.0, 56.0),
                    );
                    ui.painter().rect_filled(
                        bar,
                        0.0,
                        if self.dark {
                            Color32::from_rgb(33, 33, 36)
                        } else {
                            Color32::WHITE
                        },
                    );
                    let width = (ui.available_width() - ui.spacing().item_spacing.x) * 0.5;
                    ui.horizontal(|ui| {
                        if mobile_tab(ui, tr("Home"), !self.settings, false, width).clicked() {
                            self.settings = false;
                            self.tools_page = false;
                        }
                        if mobile_tab(ui, tr("Settings"), self.settings, true, width).clicked() {
                            self.settings = true;
                            self.tools_page = false;
                        }
                    });
                },
            );
        }
        if let Some(confirmation) = self.state.as_ref().and_then(|s| s.confirmation) {
            egui::Window::new(tr("Stop sharing?"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(&ctx, |ui| {
                    ui.label(tr("Unfinished transfers will be interrupted."));
                    ui.add_enabled_ui(self.pending.is_none(), |ui| {
                        ui.horizontal(|ui| {
                            if ui.button(tr("Keep sharing")).clicked() {
                                self.send(SessionCommand::CancelInterrupt);
                            }
                            if ui
                                .button(tr(if confirmation == share_host::Interrupt::Close {
                                    "Close app"
                                } else {
                                    "Stop now"
                                }))
                                .clicked()
                            {
                                self.send(SessionCommand::ConfirmInterrupt);
                            }
                        });
                    });
                });
        }
        if let Some(url) = self.qr.clone() {
            let mut open = true;
            egui::Window::new(tr("QR code"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(&ctx, |ui| {
                    draw_qr(ui, &url, 260.0);
                    ui.label(&url);
                });
            if !open {
                self.qr = None;
            }
        }
        if self.picker.is_some() || cfg!(target_os = "android") {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn tools_ui(&mut self, ui: &mut egui::Ui) {
        if ui.button(tr("Home")).clicked() {
            self.tools_page = false;
        }
        ui.heading(tr("Tools"));
        ui.add(
            egui::TextEdit::multiline(&mut self.shared_draft)
                .interactive(!cfg!(target_os = "android"))
                .desired_width(f32::INFINITY)
                .desired_rows(5)
                .hint_text(tr("Shared text")),
        );
        #[cfg(target_os = "android")]
        if ui.button(tr("Edit text")).clicked() {
            android::edit_text(&self.shared_draft);
        }
        let current = self.state.as_ref().and_then(|s| s.shared_text.clone());
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            ui.horizontal(|ui| {
                if ui.button(tr("Refresh")).clicked() {
                    if let Some(current) = &current {
                        self.shared_draft = current.text.clone();
                        self.shared_revision = Some(current.revision);
                    }
                }
                if ui
                    .add_enabled(
                        self.shared_draft.len() <= 32 * 1024 && self.shared_revision.is_some(),
                        egui::Button::new(tr("Send")),
                    )
                    .clicked()
                {
                    self.send(SessionCommand::PublishSharedText {
                        text: self.shared_draft.clone(),
                        expected_revision: self.shared_revision.unwrap(),
                    });
                }
                if ui.button(tr("Copy")).clicked() {
                    ui.ctx().copy_text(self.shared_draft.clone());
                }
            });
        });
        if let Some(problem) = self.state.as_ref().and_then(|s| s.tools_problem.as_ref()) {
            ui.colored_label(error_color(self.dark), problem);
        }
        if let Some(current) = current {
            if current.text == self.shared_draft {
                self.shared_revision = Some(current.revision);
            } else if Some(current.revision) != self.shared_revision {
                ui.label(tr("Shared text changed. Refresh before sending."));
            }
        }
        ui.add_space(16.0);
        ui.heading(tr("QR code"));
        if self.shared_draft.len() <= 1024 && !self.shared_draft.is_empty() {
            draw_qr(ui, &self.shared_draft, 200.0);
        }
    }
}

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([860.0, 760.0])
            .with_min_inner_size([560.0, 520.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let metadata: serde_json::Value =
        serde_json::from_str(include_str!("../../../product.json")).expect("product metadata");
    let title = format!(
        "{} — egui trial",
        metadata["name"].as_str().expect("product name")
    );
    eframe::run_native(&title, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    android::initialize(&app);
    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let _ = eframe::run_native("inout", options, Box::new(|cc| Ok(Box::new(App::new(cc)))));
}

#[cfg(target_os = "android")]
#[allow(dead_code)] // Binary stub; Android cdylib enters through android_main.
fn main() {}
