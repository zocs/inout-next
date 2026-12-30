#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};
use share_host::{
    HostController, SessionCommand, SessionSnapshot, SharingPermissions, StartOptions,
};
use share_native_slint::{
    bridge::{Bridge, BridgeUpdate},
    folders,
    qr::Symbol,
    web,
};
use std::{path::PathBuf, sync::mpsc, time::Duration};

const ACCENT: Color32 = Color32::from_rgb(0, 103, 192);

struct App {
    bridge: Bridge,
    updates: mpsc::Receiver<BridgeUpdate>,
    state: Option<SessionSnapshot>,
    pending: Option<u64>,
    folder: String,
    key: String,
    permissions: SharingPermissions,
    port: u16,
    settings: bool,
    dark: bool,
    primary: String,
    qr: Option<String>,
    picker: Option<mpsc::Receiver<Option<PathBuf>>>,
    error: Option<String>,
    product: serde_json::Value,
    common_folders: Vec<(folders::CommonFolder, PathBuf)>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        cc.egui_ctx.style_mut_of(egui::Theme::Light, |style| {
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
            style
                .text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
            style
                .text_styles
                .insert(egui::TextStyle::Heading, egui::FontId::proportional(20.0));
        });
        let (sender, updates) = mpsc::channel();
        let context = cc.egui_ctx.clone();
        let host = HostController::new_embedded(
            web::bundle().expect("Build the browser export before the native trial"),
        )
        .with_live_permissions();
        let bridge = Bridge::spawn(host, move |update| {
            let _ = sender.send(update);
            context.request_repaint();
        })
        .expect("Start the bounded host worker");
        let common_folders = folders::detect();
        let folder = common_folders
            .iter()
            .find(|(kind, _)| *kind == folders::CommonFolder::Downloads)
            .map(|(_, path)| path.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self {
            bridge,
            updates,
            state: None,
            pending: None,
            folder,
            key: String::new(),
            permissions: SharingPermissions::default(),
            port: 7100,
            settings: false,
            dark: false,
            primary: String::new(),
            qr: None,
            picker: None,
            error: None,
            product: serde_json::from_str(include_str!("../../../product.json"))
                .expect("product metadata"),
            common_folders,
        }
    }

    fn send(&mut self, command: SessionCommand) {
        match self.bridge.handle().send(command) {
            Ok(id) => {
                self.pending = Some(id);
                self.error = None;
            }
            Err(_) => self.error = Some("The service is busy. Try again.".into()),
        }
    }

    fn poll(&mut self) {
        while let Ok(update) = self.updates.try_recv() {
            if self
                .pending
                .is_some_and(|id| update.completed_command >= id)
            {
                self.pending = None;
            }
            self.state = Some(update.snapshot);
        }
        if let Some(picker) = &self.picker {
            match picker.try_recv() {
                Ok(path) => {
                    if let Some(path) = path {
                        self.folder = path.to_string_lossy().into_owned();
                    }
                    self.picker = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.picker = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn choose_folder(&mut self, ctx: &egui::Context) {
        let (sender, receiver) = mpsc::channel();
        let ctx = ctx.clone();
        self.picker = Some(receiver);
        std::thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title("Choose folder")
                .pick_folder();
            let _ = sender.send(path);
            ctx.request_repaint();
        });
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        let running = self.state.as_ref().is_some_and(|state| state.host.running);
        let busy = self.pending.is_some() || self.picker.is_some();
        ui.heading("Share files");
        ui.add_space(18.0);
        ui.label("Folder");
        ui.add_enabled_ui(!running && !busy, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.folder)
                        .desired_width((ui.available_width() - 130.0).max(100.0)),
                );
                if ui.button("Choose folder").clicked() {
                    self.choose_folder(ui.ctx());
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (kind, path) in &self.common_folders {
                    if ui.small_button(format!("{kind:?}")).clicked() {
                        self.folder = path.to_string_lossy().into_owned();
                    }
                }
            });
        });
        ui.add_space(18.0);
        ui.label("Access");
        ui.add_enabled_ui(!busy, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.permissions.upload, "Upload");
                ui.checkbox(&mut self.permissions.manage, "Manage");
                ui.checkbox(&mut self.permissions.rename, "Rename");
                ui.checkbox(&mut self.permissions.delete, "Delete");
            });
            if self.permissions.delete {
                ui.label("Deletion requires a configured access key.");
            }
            if running {
                if let Some(policy) = self.state.as_ref().and_then(|s| s.policy.clone()) {
                    let changed = policy.permissions.upload != self.permissions.upload
                        || policy.permissions.manage != self.permissions.manage
                        || policy.permissions.rename != self.permissions.rename
                        || policy.permissions.delete != self.permissions.delete;
                    if ui
                        .add_enabled(changed, egui::Button::new("Apply permissions"))
                        .clicked()
                    {
                        self.send(SessionCommand::UpdatePermissions {
                            expected_revision: policy.revision,
                            permissions: self.permissions,
                        });
                    }
                }
            } else {
                ui.horizontal(|ui| {
                    ui.label("Access key");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.key)
                            .password(true)
                            .hint_text("Optional")
                            .desired_width(220.0),
                    );
                });
            }
        });
        ui.add_space(18.0);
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
                egui::Button::new(RichText::new(label).color(Color32::WHITE))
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
                self.send(SessionCommand::StartWithPermissions {
                    root: PathBuf::from(&self.folder),
                    options: StartOptions {
                        network: true,
                        port: self.port,
                        key: (!self.key.is_empty()).then(|| self.key.clone()),
                        ..Default::default()
                    },
                    permissions: self.permissions,
                });
            }
        }
        if let Some(problem) = self.state.as_ref().and_then(|s| s.problem.as_ref()) {
            ui.colored_label(Color32::from_rgb(164, 38, 44), &problem.detail);
        }
        if let Some(error) = &self.error {
            ui.colored_label(Color32::from_rgb(164, 38, 44), error);
        }
        if running {
            self.connections(ui);
        }
        self.receipts(ui);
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
        ui.heading("Connect a device");
        let primary = self.primary.clone();
        if let Some(endpoint) = endpoints.iter().find(|e| e.url == primary) {
            ui.horizontal_wrapped(|ui| {
                ui.hyperlink(&endpoint.url);
                if ui.button("Copy").clicked() {
                    ui.ctx().copy_text(endpoint.url.clone());
                }
                if ui.button("QR code").clicked() {
                    self.qr = Some(endpoint.url.clone());
                }
            });
            draw_qr(ui, &endpoint.url, 160.0);
        }
        egui::CollapsingHeader::new(format!(
            "Other addresses ({})",
            endpoints.len().saturating_sub(1)
        ))
        .show(ui, |ui| {
            for endpoint in endpoints.iter().filter(|e| e.url != primary) {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Prefer").clicked() {
                        self.primary = endpoint.url.clone();
                    }
                    ui.hyperlink(&endpoint.url);
                    if ui.button("QR code").clicked() {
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
        ui.heading("Transfers");
        for record in state.transfers.records.iter().rev().take(20) {
            ui.horizontal_wrapped(|ui| {
                ui.label(&record.path);
                ui.label(format!("{:?} · {} bytes", record.state, record.bytes));
            });
        }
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
        let exiting = self.state.as_ref().is_some_and(|s| s.exit_ready);
        if !exiting && ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.pending.is_none() {
                self.send(SessionCommand::RequestClose);
            }
        }
        if exiting {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let fill = if self.dark {
            Color32::from_rgb(32, 32, 32)
        } else {
            Color32::from_rgb(243, 243, 243)
        };
        ui.painter().rect_filled(ui.max_rect(), 0.0, fill);
        egui::Frame::new()
            .fill(fill)
            .inner_margin(24.0)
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
        visuals.selection.stroke.color = Color32::WHITE;
        visuals.override_text_color = Some(if self.dark {
            Color32::from_rgb(245, 245, 245)
        } else {
            Color32::from_rgb(36, 36, 36)
        });
        visuals.panel_fill = if self.dark {
            Color32::from_rgb(32, 32, 32)
        } else {
            Color32::from_rgb(243, 243, 243)
        };
        ctx.set_visuals(visuals.clone());
        *ui.visuals_mut() = visuals;
        ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
        ui.spacing_mut().button_padding = egui::vec2(12.0, 8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.product["name"].as_str().unwrap_or("inout"))
                    .size(22.0)
                    .strong(),
            );
            ui.add_space(22.0);
            ui.selectable_value(&mut self.settings, false, "Home");
            ui.selectable_value(&mut self.settings, true, "Settings");
        });
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(16.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            if self
                .state
                .as_ref()
                .is_some_and(|s| s.confirmation.is_some())
            {
                ui.disable();
            }
            if self.settings {
                ui.heading("Settings");
                ui.add_space(16.0);
                ui.checkbox(&mut self.dark, "Dark appearance");
                ui.add_enabled_ui(
                    !self.state.as_ref().is_some_and(|s| s.host.running) && self.pending.is_none(),
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.label("File port");
                            ui.add(egui::DragValue::new(&mut self.port).range(1024..=65535));
                        });
                    },
                );
                ui.add_space(24.0);
                ui.heading("About");
                ui.label("A friendlier file transfer tool you control.");
                ui.label(
                    "egui framework evaluation · English interface · settings are session-only",
                );
            } else {
                self.home(ui);
            }
        });
        if let Some(confirmation) = self.state.as_ref().and_then(|s| s.confirmation) {
            egui::Window::new("Stop sharing?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(&ctx, |ui| {
                    ui.label("Unfinished transfers will be interrupted.");
                    ui.add_enabled_ui(self.pending.is_none(), |ui| {
                        ui.horizontal(|ui| {
                            if ui.button("Keep sharing").clicked() {
                                self.send(SessionCommand::CancelInterrupt);
                            }
                            if ui.button(format!("Confirm {confirmation:?}")).clicked() {
                                self.send(SessionCommand::ConfirmInterrupt);
                            }
                        });
                    });
                });
        }
        if let Some(url) = self.qr.clone() {
            let mut open = true;
            egui::Window::new("QR code")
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
        if self.picker.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([860.0, 760.0])
            .with_min_inner_size([560.0, 520.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "inout — egui trial",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
