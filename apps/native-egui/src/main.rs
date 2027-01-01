#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui::{self, Color32};
use share_host::{HostController, SessionCommand, SessionSnapshot, SharingPermissions};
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

mod design;
mod settings;
mod views;
use design::Page;
mod i18n;
#[cfg(all(test, not(target_os = "android")))]
mod ui_tests;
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
    saved_tools: bool,
    page: Page,
    activity_access: bool,
    editor: Option<views::Editor>,
    editor_focus: bool,
    notice: Option<(String, std::time::Instant)>,
    shared_draft: String,
    shared_revision: Option<u64>,
    port: u16,
    dark: bool,
    appearance: i32,
    close_action: settings::CloseAction,
    saved_close_action: settings::CloseAction,
    close_prompt: bool,
    remember_close: bool,
    hide_after_cancel: bool,
    quit_after_confirmation: bool,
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
    failed_preferences: Option<(Preferences, settings::CloseAction, bool)>,
    reduce_motion: bool,
    visible_page: Page,
    page_changed_at: std::time::Instant,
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
        let close_action =
            settings::CloseAction::load(preference_path.as_deref(), saved.close_to_background);
        let tools = settings::load_tools(preference_path.as_deref());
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
            tools,
            saved_tools: tools,
            page: Page::Share,
            activity_access: false,
            editor: None,
            editor_focus: true,
            notice: None,
            shared_draft: String::new(),
            shared_revision: None,
            port: saved.port.parse().unwrap_or(7100),
            dark: saved.appearance == 2,
            appearance: saved.appearance,
            close_action,
            saved_close_action: close_action,
            close_prompt: false,
            remember_close: false,
            hide_after_cancel: false,
            quit_after_confirmation: false,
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
            failed_preferences: None,
            reduce_motion: settings::system_reduce_motion(),
            visible_page: Page::Share,
            page_changed_at: std::time::Instant::now(),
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
            close_to_background: self.close_action == settings::CloseAction::Background,
        };
        if desired != self.saved_preferences
            || self.saved_close_action != self.close_action
            || self.saved_tools != self.tools
        {
            let attempt = (desired.clone(), self.close_action, self.tools);
            if self.failed_preferences.as_ref() == Some(&attempt) {
                return;
            }
            if let Some(path) = &self.preference_path {
                if settings::save(&desired, self.close_action, self.tools, path).is_err() {
                    self.failed_preferences = Some(attempt);
                    self.error = Some("Settings could not be saved.".into());
                    return;
                }
            }
            self.saved_preferences = desired;
            self.saved_close_action = self.close_action;
            self.saved_tools = self.tools;
            self.failed_preferences = None;
            if self.error.as_deref() == Some("Settings could not be saved.") {
                self.error = None;
            }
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
                if self.page == Page::Tools {
                    self.page = Page::Share;
                }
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
}

fn draw_qr(ui: &mut egui::Ui, url: &str, width: f32) {
    let Some(symbol) = Symbol::encode(url) else {
        ui.label("QR unavailable. Copy the address.");
        return;
    };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, width), egui::Sense::hover());
    #[cfg(test)]
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::unique("connection-qr"), rect));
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
                        self.page = Page::Share;
                        self.send(SessionCommand::RequestStop);
                    }
                    share_native_slint::desktop_status::Action::Quit if self.pending.is_none() => {
                        self.request_quit()
                    }
                    _ => {}
                }
            }
        }
        let exiting = self.state.as_ref().is_some_and(|s| s.exit_ready);
        if !exiting && ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            #[cfg(not(target_os = "android"))]
            if self.desktop_status.is_some() && self.pending.is_none() {
                match self.close_action {
                    settings::CloseAction::Background => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true))
                    }
                    settings::CloseAction::Ask => {
                        self.close_prompt = true;
                        self.remember_close = false;
                        ctx.request_repaint();
                    }
                    settings::CloseAction::Exit => self.request_quit(),
                }
            } else if self.pending.is_none() {
                self.request_quit();
            }
            #[cfg(target_os = "android")]
            {
                let _ = android::call_text("backgroundTask", None);
            }
        }
        if self.hide_after_cancel
            && self.pending.is_none()
            && self.state.as_ref().is_none_or(|s| s.confirmation.is_none())
        {
            self.hide_after_cancel = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        if self.quit_after_confirmation
            && self.pending.is_none()
            && self
                .state
                .as_ref()
                .is_some_and(|s| s.confirmation == Some(share_host::Interrupt::Close))
        {
            self.quit_after_confirmation = false;
            self.send(SessionCommand::ConfirmInterrupt);
        }
        if exiting {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.render(ui, cfg!(target_os = "android"));
        if self.picker.is_some() || cfg!(target_os = "android") {
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        }
    }
}

#[cfg(not(target_os = "android"))]
fn app_icon() -> egui::IconData {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!(
        "../../desktop/src-tauri/icons/icon-desktop.png"
    )));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().expect("shared Tauri application icon");
    let mut buffer = vec![0; reader.output_buffer_size().expect("icon size")];
    let frame = reader
        .next_frame(&mut buffer)
        .expect("decode application icon");
    buffer.truncate(frame.buffer_size());
    let rgba = match frame.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::Rgb => buffer
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|pixel| [pixel[0], pixel[1], pixel[2], 255])
            .collect(),
        _ => panic!("Application icon must use RGB or RGBA"),
    };
    egui::IconData {
        rgba,
        width: frame.width,
        height: frame.height,
    }
}

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(app_icon())
            .with_inner_size([1000.0, 740.0])
            .with_min_inner_size([560.0, 520.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let metadata: serde_json::Value =
        serde_json::from_str(include_str!("../../../product.json")).expect("product metadata");
    let title = metadata["name"].as_str().expect("product name");
    eframe::run_native(title, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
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
