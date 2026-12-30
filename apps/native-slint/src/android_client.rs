//! Native mobile composition; user files are admitted only by the host.
use crate::{
    android_platform as platform,
    bridge::{Bridge, BridgeUpdate},
    mobile_i18n as i18n,
    preferences::Preferences,
    presentation::{Access, Locale},
    qr::Symbol,
    updates::Latest,
    web,
};
use share_host::{
    HostController, SessionCommand, SessionSnapshot, SharingPermissions, StartOptions,
};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc, time::Duration};
slint::include_modules!();

struct Controller {
    bridge: Arc<Bridge>,
    state: Option<SessionSnapshot>,
    pending: Option<u64>,
    key: String,
    files: Vec<PathBuf>,
    primary: String,
    shortcuts: Vec<(String, PathBuf)>,
    text: String,
    revision: Option<u64>,
    path: Option<PathBuf>,
    saved: Preferences,
}
fn strings(rows: impl IntoIterator<Item = String>) -> ModelRc<slint::SharedString> {
    ModelRc::new(VecModel::from(
        rows.into_iter().map(Into::into).collect::<Vec<_>>(),
    ))
}
fn qr_image(text: &str) -> slint::Image {
    let Some(symbol) = Symbol::encode(text) else {
        return slint::Image::default();
    };
    let scale = 6;
    let size = (symbol.size() + 8) as u32 * scale;
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let dark = symbol.is_dark((x / scale) as i32 - 4, (y / scale) as i32 - 4);
            let value = if dark { 0 } else { 255 };
            buffer.make_mut_slice()[(y * size + x) as usize] =
                slint::Rgb8Pixel::new(value, value, value);
        }
    }
    slint::Image::from_rgb8(buffer)
}
fn labels(ui: &MobileWindow) {
    i18n::set_language(ui.get_locale() as usize);
    ui.set_appearance_labels(strings(
        ["System", "Light", "Dark"].map(|label| i18n::text(label).to_owned()),
    ));
    ui.set_labels(strings(
        [
            "Home",
            "Settings",
            "Share files",
            "Choose folder",
            "Choose files",
            "Clear",
            "Access",
            "Upload",
            "Manage",
            "Rename",
            "Delete",
            "Apply permissions",
            "Enable tools",
            "Start sharing",
            "Stop sharing",
            "Connect a device",
            "Copy",
            "Open in browser",
            "QR code",
            "Other addresses",
            "Prefer",
            "Tools",
            "Transfers",
            "Access records",
            "File port",
            "About",
            "A friendlier file transfer tool you control.",
            "Edit text",
            "Refresh",
            "Send",
            "Shared text changed. Refresh before sending.",
            "Stop sharing?",
            "Unfinished transfers will be interrupted.",
            "Keep sharing",
            "Stop now",
        ]
        .map(|label| i18n::text(label).to_owned()),
    ));
    ui.global::<Theme>().set_appearance(ui.get_appearance());
    ui.global::<Theme>().set_accent_index(2);
}
impl Controller {
    fn permissions(ui: &MobileWindow) -> SharingPermissions {
        SharingPermissions {
            upload: ui.get_upload(),
            manage: ui.get_manage(),
            rename: ui.get_rename(),
            delete: ui.get_delete(),
        }
    }
    fn save(&mut self, ui: &MobileWindow) {
        let desired = Preferences {
            locale: Some(match ui.get_locale() {
                1 => Locale::Simplified,
                2 => Locale::Traditional,
                _ => Locale::English,
            }),
            accent: 2,
            appearance: ui.get_appearance(),
            folder: ui.get_folder().to_string(),
            port: ui.get_port().to_string(),
            network: true,
            access: Access::ReadOnly,
            permissions: Some(Self::permissions(ui)),
            close_to_background: false,
        };
        if desired != self.saved {
            if let Some(path) = &self.path {
                if desired.save(path).is_err() {
                    ui.set_problem("Settings could not be saved.".into());
                    return;
                }
            }
            self.saved = desired;
        }
    }
    fn send(&mut self, ui: &MobileWindow, command: SessionCommand) {
        if self.pending.is_some() {
            return;
        }
        self.save(ui);
        match self.bridge.handle().send(command) {
            Ok(id) => {
                self.pending = Some(id);
                ui.set_busy(true);
                ui.set_problem("".into());
            }
            Err(_) => ui.set_problem("The service is busy. Try again.".into()),
        }
    }
    fn alternatives(&self) -> Vec<String> {
        self.state
            .as_ref()
            .map(|state| {
                state
                    .endpoints
                    .iter()
                    .filter(|endpoint| endpoint.url != self.primary)
                    .map(|e| e.url.clone())
                    .collect()
            })
            .unwrap_or_default()
    }
    fn render(&mut self, ui: &MobileWindow) {
        let Some(state) = &self.state else {
            return;
        };
        ui.set_running(state.host.running);
        ui.set_confirming(state.confirmation.is_some());
        ui.set_busy(self.pending.is_some() || state.confirmation.is_some());
        ui.set_read_only_files(
            !self.files.is_empty() || state.host.running && !state.host.selected_files.is_empty(),
        );
        let names = if state.host.running {
            state.host.selected_files.clone()
        } else {
            self.files
                .iter()
                .filter_map(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .take(5)
                .collect()
        };
        ui.set_selected_label(
            format!(
                "{} {}\n{}",
                names.len(),
                i18n::text("files selected (read-only)"),
                names.join("\n")
            )
            .into(),
        );
        ui.set_tools_available(state.shared_text.is_some());
        if state.shared_text.is_none() {
            self.revision = None;
            self.text.clear();
            if ui.get_page() == 2 {
                ui.set_page(0);
            }
        } else if self.revision.is_none() {
            let text = state.shared_text.as_ref().unwrap();
            self.text = text.text.clone();
            self.revision = Some(text.revision);
        }
        if let Some(text) = &state.shared_text {
            if self.text == text.text {
                self.revision = Some(text.revision);
            }
            ui.set_text_conflict(self.revision != Some(text.revision));
        } else {
            ui.set_text_conflict(false);
        }
        ui.set_shared_text(self.text.clone().into());
        ui.set_has_text_qr(!self.text.is_empty() && self.text.len() <= 1024);
        ui.set_text_qr(if self.text.len() <= 1024 {
            qr_image(&self.text)
        } else {
            slint::Image::default()
        });
        if !state.endpoints.iter().any(|e| e.url == self.primary) {
            self.primary = state
                .endpoints
                .first()
                .map(|e| e.url.clone())
                .unwrap_or_default();
        }
        ui.set_primary_address(self.primary.clone().into());
        ui.set_qr_image(qr_image(&self.primary));
        ui.set_alternatives(strings(self.alternatives()));
        ui.set_access_records(strings(state.access.iter().rev().take(30).map(|r| {
            format!(
                "{}  {}  {}  {}",
                r.peer.as_deref().unwrap_or("—"),
                r.method,
                r.route,
                r.status
            )
        })));
        ui.set_transfers(strings(
            state
                .transfers
                .records
                .iter()
                .rev()
                .take(20)
                .map(|r| format!("{}  {:?}  {} bytes", r.path, r.state, r.bytes)),
        ));
        if let Some(problem) = &state.problem {
            ui.set_problem(problem.detail.clone().into());
        }
        if let Some(problem) = &state.tools_problem {
            ui.set_problem(problem.clone().into());
        }
    }
}
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    platform::initialize(&app);
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(ui) = MobileWindow::new() else {
        return;
    };
    let updates = Arc::new(Latest::<BridgeUpdate>::default());
    let Some(bundle) = web::bundle() else {
        return;
    };
    let bridge = platform::bridge(
        HostController::new_embedded(bundle).with_live_permissions(),
        updates.clone(),
    );
    let path = platform::settings_path();
    let saved = path.as_deref().map(Preferences::load).unwrap_or_default();
    ui.set_product_name(share_domain::Product::default().name.into());
    ui.set_locale(saved.locale.unwrap_or(Locale::English).index());
    ui.set_appearance(saved.appearance);
    ui.set_folder(
        if saved.folder.is_empty() {
            platform::initial_folder()
        } else {
            saved.folder.clone()
        }
        .into(),
    );
    ui.set_port(saved.port.parse().unwrap_or(7100));
    let permissions = saved.permissions.unwrap_or_default();
    ui.set_upload(permissions.upload);
    ui.set_manage(permissions.manage);
    ui.set_rename(permissions.rename);
    ui.set_delete(permissions.delete);
    let shortcuts = platform::common_folders();
    ui.set_shortcuts(strings(shortcuts.iter().map(|(name, _)| name.clone())));
    let controller = Rc::new(RefCell::new(Controller {
        bridge,
        state: None,
        pending: None,
        key: String::new(),
        files: Vec::new(),
        primary: String::new(),
        shortcuts,
        text: String::new(),
        revision: None,
        path,
        saved,
    }));
    ui.set_system_dark(
        platform::call_text("systemAppearance", None)
            .ok()
            .as_deref()
            == Some("dark"),
    );
    labels(&ui);
    let weak = ui.as_weak();
    ui.on_select_folder(move || {
        if let Some(ui) = weak.upgrade() {
            if let Err(error) = platform::choose_folder() {
                ui.set_problem(error.into());
            }
        }
    });
    let weak = ui.as_weak();
    ui.on_select_files(move || {
        if let Some(ui) = weak.upgrade() {
            if let Err(error) = platform::choose_files() {
                ui.set_problem(error.into());
            }
        }
    });
    let c = controller.clone();
    let weak = ui.as_weak();
    ui.on_shortcut(move |index| {
        if let Some(ui) = weak.upgrade() {
            let mut c = c.borrow_mut();
            if let Some((_, path)) = c.shortcuts.get(index as usize) {
                ui.set_folder(path.to_string_lossy().into_owned().into());
                c.files.clear();
                ui.set_read_only_files(false);
            }
        }
    });
    let c = controller.clone();
    let weak = ui.as_weak();
    ui.on_clear_files(move || {
        c.borrow_mut().files.clear();
        if let Some(ui) = weak.upgrade() {
            ui.set_read_only_files(false);
        }
    });
    let weak = ui.as_weak();
    ui.on_edit_port(move || {
        if let Some(ui) = weak.upgrade() {
            let _ = platform::call_text("editPort", Some(&ui.get_port().to_string()));
        }
    });
    let c = controller.clone();
    ui.on_edit_key(move || platform::edit_key(&c.borrow().key));
    let c = controller.clone();
    let weak = ui.as_weak();
    ui.on_toggle_sharing(move || {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let mut c = c.borrow_mut();
        if ui.get_running() {
            c.send(&ui, SessionCommand::RequestStop);
        } else {
            if let Err(error) = platform::check_start(ui.get_folder().as_str()) {
                ui.set_problem(error.into());
                return;
            }
            let options = StartOptions {
                network: true,
                port: ui.get_port() as u16,
                key: (!c.key.is_empty()).then(|| c.key.clone()),
                tools: ui.get_tools(),
                ..Default::default()
            };
            let command = if c.files.is_empty() {
                SessionCommand::StartWithPermissions {
                    root: PathBuf::from(ui.get_folder().as_str()),
                    options,
                    permissions: Controller::permissions(&ui),
                }
            } else {
                SessionCommand::StartWithFiles {
                    files: c.files.clone(),
                    options,
                }
            };
            c.send(&ui, command);
        }
    });
    let c = controller.clone();
    let weak = ui.as_weak();
    ui.on_apply_permissions(move || {
        if let Some(ui) = weak.upgrade() {
            let mut c = c.borrow_mut();
            if let Some(revision) = c
                .state
                .as_ref()
                .and_then(|s| s.policy.as_ref())
                .map(|p| p.revision)
            {
                c.send(
                    &ui,
                    SessionCommand::UpdatePermissions {
                        expected_revision: revision,
                        permissions: Controller::permissions(&ui),
                    },
                );
            }
        }
    });
    let c = controller.clone();
    let weak = ui.as_weak();
    ui.on_prefer(move |index| {
        if let Some(ui) = weak.upgrade() {
            let mut c = c.borrow_mut();
            if let Some(url) = c.alternatives().get(index as usize) {
                c.primary = url.clone();
                c.render(&ui);
            }
        }
    });
    let c = controller.clone();
    ui.on_show_qr(move |index| {let c=c.borrow();let address=if index<0{Some(c.primary.clone())}else{c.alternatives().get(index as usize).cloned()};if let Some(address)=address{let _=platform::call_text("showQr",Some(&serde_json::json!({"address":address,"size":Symbol::encode(&address).map(|s|s.size()).unwrap_or(0),"dark":Symbol::encode(&address).map(|s|(0..s.size()).flat_map(|y|(0..s.size()).map(move |x|(x,y))).filter(|(x,y)|s.is_dark(*x,*y)).map(|(x,y)|y*s.size()+x).collect::<Vec<_>>()).unwrap_or_default()}).to_string()));}});
    let c = controller.clone();
    ui.on_copy_address(move || {
        let _ = platform::call_text("copyText", Some(&c.borrow().primary));
    });
    let c = controller.clone();
    ui.on_open_address(move || {
        let _ = platform::call_text("openLink", Some(&c.borrow().primary));
    });
    let c = controller.clone();
    ui.on_open_tools(move || {
        let c = c.borrow();
        if let Some(port) = c
            .state
            .as_ref()
            .and_then(|s| s.host.active_settings.as_ref())
            .filter(|s| s.tools)
            .and_then(|s| s.tools_port)
        {
            if let Some((host, _)) = c.primary.rsplit_once(':') {
                let _ =
                    platform::call_text("openLink", Some(&format!("{host}:{port}/?view=tools")));
            }
        }
    });
    let c = controller.clone();
    ui.on_edit_text(move || platform::edit_text(&c.borrow().text));
    let c = controller.clone();
    let weak = ui.as_weak();
    ui.on_refresh_text(move || {
        if let Some(ui) = weak.upgrade() {
            let mut c = c.borrow_mut();
            if let Some(text) = c.state.as_ref().and_then(|s| s.shared_text.clone()) {
                c.text = text.text;
                c.revision = Some(text.revision);
                c.render(&ui);
            }
        }
    });
    let c = controller.clone();
    let weak = ui.as_weak();
    ui.on_publish_text(move || {
        if let Some(ui) = weak.upgrade() {
            let mut c = c.borrow_mut();
            if c.text.len() > 32 * 1024 {
                ui.set_problem("Shared text exceeds 32 KiB.".into());
                return;
            }
            if let Some(revision) = c.revision {
                let text = c.text.clone();
                c.send(
                    &ui,
                    SessionCommand::PublishSharedText {
                        text,
                        expected_revision: revision,
                    },
                );
            }
        }
    });
    let c = controller.clone();
    ui.on_copy_text(move || {
        let _ = platform::call_text("copyText", Some(&c.borrow().text));
    });
    let c = controller.clone();
    let weak = ui.as_weak();
    ui.on_cancel_stop(move || {
        if let Some(ui) = weak.upgrade() {
            c.borrow_mut().send(&ui, SessionCommand::CancelInterrupt);
        }
    });
    let c = controller.clone();
    let weak = ui.as_weak();
    ui.on_confirm_stop(move || {
        if let Some(ui) = weak.upgrade() {
            c.borrow_mut().send(&ui, SessionCommand::ConfirmInterrupt);
        }
    });
    let weak = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(250),
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut c = controller.borrow_mut();
            let mut changed = false;
            if ui.get_locale() as usize != i18n::language() {
                labels(&ui);
                changed = true;
            }
            ui.set_system_dark(
                platform::call_text("systemAppearance", None)
                    .ok()
                    .as_deref()
                    == Some("dark"),
            );
            let dark = ui.get_appearance() == 2 || ui.get_appearance() == 0 && ui.get_system_dark();
            let _ = platform::call_text("setAppearance", Some(if dark { "dark" } else { "light" }));
            ui.global::<Theme>().set_appearance(ui.get_appearance());
            if let Some(folder) = platform::take_folder() {
                ui.set_folder(folder.into());
                c.files.clear();
                changed = true;
            }
            if let Some(files) = platform::take_files() {
                c.files = files;
                changed = true;
            }
            if let Some(text) = platform::take_edit("takeText") {
                c.text = text;
                changed = true;
            }
            if let Some(port) = platform::take_edit("takePort") {
                match port.parse::<u16>() {
                    Ok(port) if port >= 1024 => ui.set_port(i32::from(port)),
                    _ => ui.set_problem("Choose a port from 1024 to 65535.".into()),
                }
            }
            if let Some(key) = platform::take_edit("takeKey") {
                c.key = key;
                changed = true;
            }
            ui.set_key_label(
                if c.key.is_empty() {
                    i18n::text("Access key").to_owned()
                } else {
                    format!("{} ••••", i18n::text("Access key"))
                }
                .into(),
            );
            if let Some(update) = updates.take() {
                if c.pending.is_some_and(|id| update.completed_command >= id) {
                    c.pending = None;
                }
                c.state = Some(update.snapshot);
                changed = true;
            }
            if changed {
                c.render(&ui);
            }
            c.save(&ui);
        },
    );
    let _ = ui.run();
}
