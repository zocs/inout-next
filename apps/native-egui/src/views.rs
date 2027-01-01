use super::{
    design::{self, Icon, Page, Palette},
    draw_qr, tr, App,
};
use eframe::egui::{self, Color32, RichText};
use share_host::{SessionCommand, StartOptions};
use std::{path::PathBuf, time::Duration};

// Android edits through system dialogs; desktop owns the in-app editor.
#[cfg_attr(target_os = "android", allow(dead_code))]
pub enum Editor {
    Folder(String),
    Key(String),
}

impl App {
    pub(super) fn request_quit(&mut self) {
        self.close_prompt = false;
        self.quit_after_confirmation = self.running();
        self.send(SessionCommand::RequestClose);
    }
    fn keep_background(&mut self, ctx: &egui::Context) {
        self.close_prompt = false;
        if self.remember_close {
            self.close_action = super::settings::CloseAction::Background;
            self.save_preferences();
        }
        if self
            .state
            .as_ref()
            .is_some_and(|s| s.confirmation.is_some())
        {
            self.hide_after_cancel = true;
            self.send(SessionCommand::CancelInterrupt);
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
    }
    pub fn render(&mut self, ui: &mut egui::Ui, mobile: bool) {
        let ctx = ui.ctx().clone();
        self.dark = self.appearance == 2
            || self.appearance == 0 && ctx.system_theme() == Some(egui::Theme::Dark);
        #[cfg(target_os = "android")]
        {
            if self.appearance == 0 {
                self.dark = super::android::call_text("systemAppearance", None)
                    .ok()
                    .as_deref()
                    == Some("dark");
            }
            let _ = super::android::call_text(
                "setAppearance",
                Some(if self.dark { "dark" } else { "light" }),
            );
        }
        design::configure(&ctx, self.dark, mobile, self.reduce_motion);
        *ui.style_mut() = (*ctx.style_of(if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        }))
        .clone();
        let p = Palette::new(self.dark);
        let blocked = self
            .state
            .as_ref()
            .is_some_and(|s| s.confirmation.is_some())
            || self.qr.is_some()
            || self.editor.is_some()
            || self.close_prompt;
        ui.add_enabled_ui(!blocked, |ui| {
            if mobile {
                egui::Panel::bottom("navigation")
                    .exact_size(68.)
                    .frame(
                        egui::Frame::new()
                            .fill(p.surface)
                            .inner_margin(egui::Margin {
                                left: 16,
                                right: 16,
                                top: 4,
                                bottom: 8,
                            }),
                    )
                    .show(ui, |ui| {
                        let width = (ui.available_width() - 16.) / 3.;
                        ui.horizontal(|ui| {
                            for page in [Page::Share, Page::Activity, Page::Settings] {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(width, 56.),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        if design::navigation(
                                            ui,
                                            page,
                                            self.page == page
                                                || self.page == Page::Tools && page == Page::Share,
                                            p,
                                            true,
                                        )
                                        .clicked()
                                        {
                                            self.page = page;
                                        }
                                    },
                                );
                            }
                        });
                    });
            } else if ui.available_width() >= 760. {
                egui::Panel::left("sidebar")
                    .exact_size(190.)
                    .resizable(false)
                    .frame(egui::Frame::new().fill(p.sidebar).inner_margin(16))
                    .show(ui, |ui| {
                        ui.add_space(12.);
                        ui.label(
                            RichText::new(self.product["name"].as_str().unwrap_or("inout"))
                                .size(22.)
                                .strong(),
                        );
                        ui.add_space(24.);
                        for page in [Page::Share, Page::Activity, Page::Settings] {
                            if design::navigation(ui, page, self.page == page, p, false).clicked() {
                                self.page = page;
                            }
                        }
                        if self.tools_available() {
                            ui.add_space(18.);
                            design::section(ui, tr("Session"), p);
                            if design::navigation(
                                ui,
                                Page::Tools,
                                self.page == Page::Tools,
                                p,
                                false,
                            )
                            .clicked()
                            {
                                self.page = Page::Tools;
                            }
                        }
                    });
            }
            if self.page == Page::Share && mobile {
                egui::Panel::bottom("sharing-actions")
                    .frame(
                        egui::Frame::new()
                            .fill(p.background)
                            .inner_margin(if mobile { 16 } else { 24 }),
                    )
                    .show(ui, |ui| {
                        let width = ui.available_width().min(620.);
                        let inset = (ui.available_width() - width) * 0.5;
                        ui.horizontal_top(|ui| {
                            ui.add_space(inset);
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, 0.),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(width);
                                    self.sharing_actions(ui, p, mobile);
                                },
                            );
                        });
                    });
            }
            egui::Panel::top("toolbar")
                .frame(
                    egui::Frame::new()
                        .fill(p.background)
                        .inner_margin(if mobile { 20 } else { 24 }),
                )
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading(RichText::new(tr(self.page.title())).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let running = self.running();
                            ui.label(
                                RichText::new(tr(if running { "Sharing" } else { "Stopped" }))
                                    .size(12.)
                                    .color(p.secondary),
                            );
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(7., 7.), egui::Sense::hover());
                            ui.painter().circle_filled(
                                rect.center(),
                                3.5,
                                if running {
                                    Color32::from_rgb(36, 151, 77)
                                } else {
                                    p.secondary
                                },
                            );
                        });
                    });
                    if !mobile && ctx.content_rect().width() < 760. {
                        ui.add_space(8.);
                        ui.horizontal(|ui| {
                            for page in [Page::Share, Page::Activity, Page::Settings] {
                                if ui
                                    .selectable_label(self.page == page, tr(page.title()))
                                    .clicked()
                                {
                                    self.page = page;
                                }
                            }
                        });
                    }
                });
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(p.background)
                        .inner_margin(egui::Margin {
                            left: if mobile { 16 } else { 24 },
                            right: if mobile { 16 } else { 24 },
                            top: 0,
                            bottom: 16,
                        }),
                )
                .show(ui, |ui| {
                    if self.visible_page != self.page {
                        self.visible_page = self.page;
                        self.page_changed_at = std::time::Instant::now();
                    }
                    let progress = if self.reduce_motion {
                        1.
                    } else {
                        (self.page_changed_at.elapsed().as_secs_f32() / 0.18).min(1.)
                    };
                    if progress < 1. {
                        ui.ctx().request_repaint();
                    }
                    ui.multiply_opacity(0.65 + progress * 0.35);
                    egui::ScrollArea::vertical()
                        .id_salt(self.page.title())
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let width =
                                ui.available_width()
                                    .min(if !mobile && self.page == Page::Share {
                                        900.
                                    } else {
                                        620.
                                    });
                            let inset = (ui.available_width() - width) * 0.5;
                            ui.horizontal_top(|ui| {
                                ui.add_space(inset);
                                ui.allocate_ui_with_layout(
                                    egui::vec2(width, 0.),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.set_width(width);
                                        match self.page {
                                            Page::Share => self.share_view(ui, p, mobile),
                                            Page::Activity => self.activity_view(ui, p),
                                            Page::Settings => self.settings_view(ui, p),
                                            Page::Tools => self.tools_view(ui, p, mobile),
                                        }
                                        self.problem_view(ui, p);
                                    },
                                );
                            });
                        });
                });
        });
        self.modals(&ctx, p);
        self.save_preferences();
        if let Some((text, started)) = &self.notice {
            if started.elapsed() < Duration::from_secs(2) {
                egui::Area::new(egui::Id::unique("notice"))
                    .anchor(
                        egui::Align2::CENTER_BOTTOM,
                        egui::vec2(0., if mobile { -88. } else { -24. }),
                    )
                    .order(egui::Order::Tooltip)
                    .show(&ctx, |ui| {
                        egui::Frame::new()
                            .fill(p.text)
                            .corner_radius(12)
                            .inner_margin(12)
                            .show(ui, |ui| {
                                ui.label(RichText::new(text).color(p.surface));
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(200));
            } else {
                self.notice = None;
            }
        }
    }

    fn running(&self) -> bool {
        self.state.as_ref().is_some_and(|s| s.host.running)
    }
    fn busy(&self) -> bool {
        self.pending.is_some() || self.picker.is_some()
    }
    fn tools_available(&self) -> bool {
        self.state.as_ref().is_some_and(|s| s.shared_text.is_some())
    }
    fn copy(&mut self, ui: &egui::Ui, text: String) {
        ui.ctx().copy_text(text);
        self.notice = Some((tr("Copied").into(), std::time::Instant::now()));
    }

    fn share_view(&mut self, ui: &mut egui::Ui, p: Palette, mobile: bool) {
        if mobile {
            self.share_details(ui, p, true);
        } else if ui.available_width() >= 640. {
            let right = (ui.available_width() / 3.).max(300.);
            let left = ui.available_width() - right - 20.;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(left, 0.),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(left);
                        self.share_details(ui, p, false);
                    },
                );
                ui.add_space(12.);
                ui.allocate_ui_with_layout(
                    egui::vec2(right, 0.),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(right);
                        self.desktop_share_action(ui, p);
                    },
                );
            });
        } else {
            self.desktop_share_action(ui, p);
            ui.add_space(12.);
            self.share_details(ui, p, false);
        }
    }

    fn desktop_share_action(&mut self, ui: &mut egui::Ui, p: Palette) {
        let duration = if self.reduce_motion { 0. } else { 0.28 };
        let running = self.running();
        let progress = ui.ctx().animate_bool_with_time_and_easing(
            egui::Id::unique("share-qr-reveal"),
            running,
            duration,
            egui::emath::easing::cubic_out,
        );
        if running {
            self.connection_view_animated(ui, p, progress);
            ui.add_space(12.);
        } else {
            design::section(ui, tr("Share"), p);
        }
        design::group(ui, p, |ui| {
            self.sharing_actions(ui, p, true);
        });
    }

    fn share_details(&mut self, ui: &mut egui::Ui, p: Palette, show_connection: bool) {
        let running = self.running();
        let busy = self.busy();
        if running {
            if show_connection {
                self.connection_view(ui, p);
                ui.add_space(12.);
            }
            design::group(ui, p, |ui| {
                self.source_summary(ui, p);
            });
            ui.add_space(12.);
            if self.files_mode() {
                design::group(ui, p, |ui| {
                    ui.label(tr("Read-only"));
                });
            } else {
                design::group(ui, p, |ui| {
                    egui::CollapsingHeader::new(tr("Access")).show(ui, |ui| {
                        self.permission_rows(ui, p);
                        self.apply_permissions(ui);
                    });
                });
            }
            if self.tools_available() {
                ui.add_space(12.);
                design::group(ui, p, |ui| {
                    ui.horizontal(|ui| {
                        design::icon(ui, Icon::Tools, p.accent, 22.);
                        if design::action(ui, tr("Tools"), false, false).clicked() {
                            self.page = Page::Tools;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(url) = self.tools_url() {
                                if design::icon_button(ui, Icon::Browser, tr("Open in browser"), p)
                                    .clicked()
                                {
                                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                                }
                            }
                        });
                    });
                });
            }
        } else {
            design::section(ui, tr("Selection"), p);
            design::group(ui, p, |ui| {
                self.source_summary(ui, p);
                ui.add_space(8.);
                ui.add_enabled_ui(!busy, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if design::action(ui, tr("Choose folder"), false, false).clicked() {
                            self.choose_folder(ui.ctx());
                        }
                        if design::action(ui, tr("Choose files"), false, false).clicked() {
                            self.choose_files(ui.ctx());
                        }
                        if !self.selected_files.is_empty()
                            && design::action(ui, tr("Clear"), false, false).clicked()
                        {
                            self.selected_files.clear();
                        }
                        #[cfg(not(target_os = "android"))]
                        if ui.small_button(tr("Edit path")).clicked() {
                            self.editor = Some(Editor::Folder(self.folder.clone()));
                        }
                    });
                    ui.add_space(6.);
                    design::separator(ui, p);
                    ui.add_space(6.);
                    ui.label(RichText::new(tr("Quick folders")).strong());
                    ui.horizontal_wrapped(|ui| {
                        for (kind, path) in &self.common_folders {
                            let label = match kind.as_str() {
                                "Downloads" => tr("Downloads"),
                                "Pictures" => tr("Pictures"),
                                "Documents" => tr("Documents"),
                                "Home" => tr("Home folder"),
                                "Desktop" => tr("Desktop"),
                                _ => kind.as_str(),
                            };
                            let selected = self.selected_files.is_empty()
                                && self.folder == path.to_string_lossy();
                            if egui::Frame::new()
                                .fill(if selected { p.sidebar } else { p.surface })
                                .stroke(egui::Stroke::new(
                                    1.,
                                    if selected { p.accent } else { p.separator },
                                ))
                                .corner_radius(8)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        design::icon(ui, Icon::Folder, p.accent, 18.);
                                        ui.add(
                                            egui::Button::new(RichText::new(label).color(p.accent))
                                                .frame(false),
                                        )
                                        .on_hover_text(path.to_string_lossy())
                                    })
                                    .inner
                                })
                                .inner
                                .clicked()
                            {
                                self.folder = path.to_string_lossy().into_owned();
                                self.selected_files.clear();
                            }
                        }
                    });
                });
            });
            design::section(ui, tr("Access"), p);
            design::group(ui, p, |ui| {
                if self.files_mode() {
                    ui.label(tr("Read-only"));
                } else {
                    self.permission_rows(ui, p);
                }
                design::separator(ui, p);
                ui.add_enabled_ui(!busy, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(tr("Access key"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(tr(if self.key.is_empty() {
                                            "Not set"
                                        } else {
                                            "Set"
                                        }))
                                        .color(p.accent),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                #[cfg(target_os = "android")]
                                super::android::edit_key(&self.key);
                                #[cfg(not(target_os = "android"))]
                                {
                                    self.editor = Some(Editor::Key(self.key.clone()));
                                }
                            }
                        });
                    });
                });
            });
            ui.add_space(12.);
            design::group(ui, p, |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    toggle_row(ui, tr("Enable tools page"), &mut self.tools, p);
                });
            });
        }
    }

    fn sharing_actions(&mut self, ui: &mut egui::Ui, p: Palette, mobile: bool) {
        let running = self.running();
        let busy = self.busy();
        ui.add_enabled_ui(!busy, |ui| {
            let label = tr(if busy {
                "Working…"
            } else if running {
                "Stop sharing"
            } else {
                "Start sharing"
            });
            let button = egui::Button::new((
                egui::Atom::grow(),
                RichText::new(label).color(Color32::WHITE).strong(),
                egui::Atom::grow(),
            ))
            .fill(if running {
                Color32::from_rgb(204, 45, 45)
            } else {
                design::BLUE
            })
            .min_size(egui::vec2(
                if mobile { ui.available_width() } else { 180. },
                if mobile { 50. } else { 38. },
            ));
            if ui.add(button).clicked() {
                self.toggle_sharing();
            }
        });
        let counts = self
            .state
            .as_ref()
            .map(|s| (s.transfers.records.len(), s.access.len()))
            .unwrap_or_default();
        if counts != (0, 0) {
            ui.add_space(12.);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} {} · {} {}",
                        counts.0,
                        tr("Transfers"),
                        counts.1,
                        tr("Requests")
                    ))
                    .small()
                    .color(p.secondary),
                );
                if ui
                    .add(
                        egui::Button::new(RichText::new(tr("View activity")).color(p.accent))
                            .frame(false),
                    )
                    .clicked()
                {
                    self.page = Page::Activity;
                }
            });
        }
    }

    fn source_summary(&self, ui: &mut egui::Ui, p: Palette) {
        let files = self.files_mode();
        let names = if self.running() {
            self.state
                .as_ref()
                .map(|s| s.host.selected_files.clone())
                .unwrap_or_default()
        } else {
            self.selected_files
                .iter()
                .filter_map(|p| p.file_name())
                .map(|s| s.to_string_lossy().into_owned())
                .collect()
        };
        let folder = if self.running() {
            self.state
                .as_ref()
                .and_then(|s| s.host.root.as_ref())
                .cloned()
                .unwrap_or_else(|| self.folder.clone())
        } else {
            self.folder.clone()
        };
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(42., 42.), egui::Sense::hover());
            ui.painter().rect_filled(rect, 10., p.background);
            design::symbol(
                ui.painter(),
                rect.shrink(8.),
                if files { Icon::Files } else { Icon::Folder },
                p.accent,
            );
            ui.vertical(|ui| {
                let title = if files {
                    format!("{} {}", names.len(), tr("Selected files"))
                } else {
                    PathBuf::from(&folder)
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| tr("Choose folder").into())
                };
                ui.label(RichText::new(title).strong());
                ui.add(
                    egui::Label::new(
                        RichText::new(if files {
                            names.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
                        } else {
                            folder
                        })
                        .small()
                        .color(p.secondary),
                    )
                    .wrap(),
                );
            });
        });
    }

    fn permission_rows(&mut self, ui: &mut egui::Ui, p: Palette) {
        let busy = self.busy();
        let has_key = if self.running() {
            self.state
                .as_ref()
                .is_some_and(|s| s.policy.as_ref().is_some_and(|p| p.auth_required))
        } else {
            !self.key.is_empty()
        };
        ui.add_enabled_ui(!busy, |ui| {
            toggle_row(ui, tr("Allow uploads"), &mut self.permissions.upload, p);
            design::separator(ui, p);
            toggle_row(
                ui,
                tr("Allow file management"),
                &mut self.permissions.manage,
                p,
            );
            egui::CollapsingHeader::new(tr("More permissions")).show(ui, |ui| {
                toggle_row(ui, tr("Rename"), &mut self.permissions.rename, p);
                ui.add_enabled_ui(has_key, |ui| {
                    toggle_row(ui, tr("Delete"), &mut self.permissions.delete, p);
                });
                if !has_key {
                    ui.label(
                        RichText::new(tr("Set an access key to allow deletion."))
                            .small()
                            .color(p.secondary),
                    );
                }
            });
        });
    }
    fn apply_permissions(&mut self, ui: &mut egui::Ui) {
        if let Some(policy) = self.state.as_ref().and_then(|s| s.policy.clone()) {
            if ui
                .add_enabled(
                    !self.busy() && policy.permissions != self.permissions.into(),
                    egui::Button::new(tr("Apply permissions")),
                )
                .clicked()
            {
                self.send(SessionCommand::UpdatePermissions {
                    expected_revision: policy.revision,
                    permissions: self.permissions,
                });
            }
        }
    }
    fn toggle_sharing(&mut self) {
        if self.running() {
            self.send(SessionCommand::RequestStop);
            return;
        }
        #[cfg(target_os = "android")]
        if let Err(error) = super::android::check_start(&self.folder) {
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
        if self.files_mode() {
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

    fn connection_view(&mut self, ui: &mut egui::Ui, p: Palette) {
        self.connection_view_animated(ui, p, 1.);
    }
    fn connection_view_animated(&mut self, ui: &mut egui::Ui, p: Palette, progress: f32) {
        let endpoints = self
            .state
            .as_ref()
            .map(|s| s.endpoints.clone())
            .unwrap_or_default();
        if !endpoints.iter().any(|e| e.url == self.primary) {
            self.primary = endpoints.first().map(|e| e.url.clone()).unwrap_or_default();
        }
        let primary = self.primary.clone();
        design::group(ui, p, |ui| {
            ui.label(RichText::new(tr("Connect a device")).size(18.).strong());
            ui.add_space(10.);
            if primary.is_empty() {
                ui.label(tr("No address available"));
                return;
            }
            let width = ui.available_width();
            ui.horizontal(|ui| {
                let maximum = width.min(214.);
                let qr_size = (80. + (maximum - 80.) * progress).min(maximum);
                ui.add_space(((width - qr_size) / 2.).max(0.));
                draw_qr(ui, &primary, qr_size);
            });
            ui.add_space(10.);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.;
                let action_width = ui.spacing().interact_size.y.max(36.) * 3. + 6. * 3.;
                let address_width = (ui.available_width() - action_width).max(24.);
                ui.add_sized(
                    egui::vec2(address_width, ui.spacing().interact_size.y),
                    egui::Label::new(RichText::new(&primary).color(p.text)).truncate(),
                )
                .on_hover_text(&primary);
                if design::icon_button(ui, Icon::Clipboard, tr("Copy link"), p).clicked() {
                    self.copy(ui, primary.clone());
                }
                if design::icon_button(ui, Icon::Browser, tr("Open in browser"), p).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(primary.clone()));
                }
                if design::icon_button(ui, Icon::Qr, tr("QR code"), p).clicked() {
                    self.qr = Some(primary.clone());
                }
            });
            if endpoints.len() > 1 {
                ui.add_space(8.);
                design::separator(ui, p);
                egui::CollapsingHeader::new(format!(
                    "{} ({})",
                    tr("Other addresses"),
                    endpoints.len() - 1
                ))
                .show(ui, |ui| {
                    for e in endpoints.iter().filter(|e| e.url != primary) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.;
                            let action_width = ui.spacing().interact_size.y.max(36.) * 3. + 6. * 3.;
                            ui.add_sized(
                                egui::vec2(
                                    (ui.available_width() - action_width).max(24.),
                                    ui.spacing().interact_size.y,
                                ),
                                egui::Label::new(&e.url).truncate(),
                            )
                            .on_hover_text(&e.url);
                            if design::icon_button(ui, Icon::Clipboard, tr("Copy link"), p)
                                .clicked()
                            {
                                self.copy(ui, e.url.clone());
                            }
                            if design::icon_button(ui, Icon::Browser, tr("Open in browser"), p)
                                .clicked()
                            {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(e.url.clone()));
                            }
                            if design::icon_button(ui, Icon::Qr, tr("QR code"), p).clicked() {
                                self.qr = Some(e.url.clone());
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.button(tr("Prefer")).clicked() {
                                self.primary = e.url.clone();
                            }
                        });
                        ui.add_space(6.);
                    }
                });
            }
        });
    }
    fn tools_url(&self) -> Option<String> {
        let port = self
            .state
            .as_ref()?
            .host
            .active_settings
            .as_ref()?
            .tools_port?;
        self.primary
            .rsplit_once(':')
            .map(|(host, _)| format!("{host}:{port}/?view=tools"))
    }

    fn settings_view(&mut self, ui: &mut egui::Ui, p: Palette) {
        design::section(ui, tr("Appearance"), p);
        design::group(ui, p, |ui| {
            toggle_row(ui, tr("Reduce motion"), &mut self.reduce_motion, p);
            design::separator(ui, p);
            ui.horizontal_wrapped(|ui| {
                for (index, label) in ["System", "Light", "Dark"].iter().enumerate() {
                    ui.selectable_value(&mut self.appearance, index as i32, tr(label));
                }
            });
            design::separator(ui, p);
            ui.horizontal(|ui| {
                ui.label(tr("Language"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut language = super::i18n::language();
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(["English", "简体中文", "繁體中文"][language])
                        .show_ui(ui, |ui| {
                            for (index, label) in
                                ["English", "简体中文", "繁體中文"].iter().enumerate()
                            {
                                ui.selectable_value(&mut language, index, *label);
                            }
                        });
                    super::i18n::set_language(language);
                });
            });
        });
        design::section(ui, tr("Sharing"), p);
        design::group(ui, p, |ui| {
            ui.horizontal(|ui| {
                ui.label(tr("File port"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_enabled_ui(!self.running() && !self.busy(), |ui| {
                        #[cfg(not(target_os = "android"))]
                        ui.add(egui::DragValue::new(&mut self.port).range(1024..=65535));
                        #[cfg(target_os = "android")]
                        if ui.button(self.port.to_string()).clicked() {
                            if let Err(e) =
                                super::android::call_text("editPort", Some(&self.port.to_string()))
                            {
                                self.error = Some(e);
                            }
                        }
                    });
                });
            });
            #[cfg(not(target_os = "android"))]
            {
                design::separator(ui, p);
                ui.horizontal(|ui| {
                    ui.label(tr("When closing"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("close-action")
                            .selected_text(tr(self.close_action.label()))
                            .show_ui(ui, |ui| {
                                for action in [
                                    super::settings::CloseAction::Ask,
                                    super::settings::CloseAction::Background,
                                    super::settings::CloseAction::Exit,
                                ] {
                                    ui.add_enabled_ui(
                                        action != super::settings::CloseAction::Background
                                            || self.desktop_status.is_some(),
                                        |ui| {
                                            ui.selectable_value(
                                                &mut self.close_action,
                                                action,
                                                tr(action.label()),
                                            );
                                        },
                                    );
                                }
                            });
                    });
                });
            }
        });
        design::section(ui, tr("About"), p);
        design::group(ui, p, |ui| {
            ui.label(RichText::new("© 2027 Zachary Jiang").strong());
            ui.label(
                RichText::new(tr("A friendlier file transfer tool you control."))
                    .color(p.secondary),
            );
            ui.hyperlink_to("@zocs", "https://github.com/zocs");
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    self.product["name"].as_str().unwrap_or("inout"),
                    self.product["version"].as_str().unwrap_or("")
                ))
                .small()
                .color(p.secondary),
            );
        });
        self.save_preferences();
    }

    fn activity_view(&mut self, ui: &mut egui::Ui, p: Palette) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.activity_access, false, tr("Transfers"));
            ui.selectable_value(&mut self.activity_access, true, tr("Access records"));
        });
        ui.add_space(12.);
        let Some(state) = &self.state else {
            empty(
                ui,
                p,
                tr("No transfers yet"),
                tr("Start sharing to see activity here."),
            );
            return;
        };
        if self.activity_access {
            if state.access.is_empty() {
                empty(
                    ui,
                    p,
                    tr("No requests yet"),
                    tr("Connections appear here when someone accesses your share."),
                );
                return;
            }
            design::group(ui, p, |ui| {
                for (index, record) in state.access.iter().rev().take(100).enumerate() {
                    if index > 0 {
                        design::separator(ui, p);
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(record.peer.as_deref().unwrap_or("—")).strong());
                        ui.label(format!("{} {}", record.method, record.status));
                    });
                    ui.add(
                        egui::Label::new(RichText::new(&record.route).small().color(p.secondary))
                            .wrap(),
                    );
                }
            });
        } else {
            if state.transfers.records.is_empty() {
                empty(
                    ui,
                    p,
                    tr("No transfers yet"),
                    tr("Files sent and received appear here."),
                );
                return;
            }
            design::group(ui, p, |ui| {
                for (index, record) in state.transfers.records.iter().rev().take(100).enumerate() {
                    if index > 0 {
                        design::separator(ui, p);
                    }
                    ui.add(egui::Label::new(RichText::new(&record.path).strong()).wrap());
                    let status = match record.state {
                        share_http::TransferState::Active => "Transferring",
                        share_http::TransferState::Published => "Saved",
                        share_http::TransferState::Served => "Sent",
                        share_http::TransferState::Interrupted => "Interrupted",
                        share_http::TransferState::Failed => "Failed",
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(tr(status)).small().color(p.secondary));
                        ui.label(
                            RichText::new(design::bytes(record.bytes))
                                .small()
                                .color(p.secondary),
                        );
                    });
                    if let Some(total) = record.total.filter(|total| *total > 0) {
                        if status == "Transferring" {
                            ui.add(egui::ProgressBar::new(
                                (record.bytes as f64 / total as f64).min(1.) as f32,
                            ));
                        }
                    }
                }
            });
        }
    }

    fn tools_view(&mut self, ui: &mut egui::Ui, p: Palette, mobile: bool) {
        if !self.tools_available() {
            self.page = Page::Share;
            return;
        }
        if ui
            .add(
                egui::Button::new(RichText::new(tr("Back to sharing")).color(p.accent))
                    .frame(false),
            )
            .clicked()
        {
            self.page = Page::Share;
        }
        design::section(ui, tr("Shared text"), p);
        let current = self.state.as_ref().and_then(|s| s.shared_text.clone());
        if let Some(current) = &current {
            if current.text == self.shared_draft {
                self.shared_revision = Some(current.revision);
            }
        }
        design::group(ui, p, |ui| {
            if mobile {
                ui.add(
                    egui::Label::new(if self.shared_draft.is_empty() {
                        tr("No shared text")
                    } else {
                        &self.shared_draft
                    })
                    .wrap(),
                );
            } else {
                ui.add(
                    egui::TextEdit::multiline(&mut self.shared_draft)
                        .desired_width(f32::INFINITY)
                        .desired_rows(6)
                        .hint_text(tr("Shared text")),
                );
            }
            ui.add_enabled_ui(!self.busy(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    #[cfg(target_os = "android")]
                    if design::action(ui, tr("Edit text"), false, false).clicked() {
                        super::android::edit_text(&self.shared_draft);
                    }
                    if design::action(ui, tr("Refresh"), false, false).clicked() {
                        if let Some(c) = &current {
                            self.shared_draft = c.text.clone();
                            self.shared_revision = Some(c.revision);
                        }
                    }
                    if ui
                        .add_enabled(
                            self.shared_draft.len() <= 32768 && self.shared_revision.is_some(),
                            egui::Button::new(RichText::new(tr("Send")).color(Color32::WHITE))
                                .fill(design::BLUE),
                        )
                        .clicked()
                    {
                        if let Some(revision) = self.shared_revision {
                            self.send(SessionCommand::PublishSharedText {
                                text: self.shared_draft.clone(),
                                expected_revision: revision,
                            });
                        }
                    }
                    if design::icon_button(ui, Icon::Clipboard, tr("Copy"), p).clicked() {
                        self.copy(ui, self.shared_draft.clone());
                    }
                });
            });
            if current
                .as_ref()
                .is_some_and(|c| Some(c.revision) != self.shared_revision)
            {
                ui.label(
                    RichText::new(tr("Shared text changed. Refresh before sending."))
                        .color(p.error),
                );
            }
            if let Some(url) = self.tools_url() {
                if design::icon_button(ui, Icon::Browser, tr("Open in browser"), p).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
            }
        });
        if !self.shared_draft.is_empty() && self.shared_draft.len() <= 1024 {
            design::section(ui, tr("QR code"), p);
            design::group(ui, p, |ui| {
                draw_qr(ui, &self.shared_draft, 200.);
            });
        }
    }

    fn problem_view(&mut self, ui: &mut egui::Ui, p: Palette) {
        let problem = self
            .state
            .as_ref()
            .and_then(|s| s.problem.as_ref())
            .map(|p| p.detail.clone())
            .or_else(|| self.error.clone());
        if self.failed_preferences.is_some() && problem.is_none() {
            ui.add_space(12.);
            design::group(ui, p, |ui| {
                if ui.button(tr("Retry saving settings")).clicked() {
                    self.failed_preferences = None;
                    self.save_preferences();
                }
            });
        }
        if let Some(problem) = problem {
            ui.add_space(12.);
            design::group(ui, p, |ui| {
                ui.add(egui::Label::new(RichText::new(problem).color(p.error)).wrap());
                if self.failed_preferences.is_some()
                    && ui.button(tr("Retry saving settings")).clicked()
                {
                    self.failed_preferences = None;
                    self.save_preferences();
                }
                if self.error.is_some() && ui.button(tr("Dismiss")).clicked() {
                    self.error = None;
                }
            });
        }
        if self.page == Page::Tools {
            if let Some(error) = self.state.as_ref().and_then(|s| s.tools_problem.as_ref()) {
                ui.colored_label(p.error, error);
            }
        }
    }

    fn modals(&mut self, ctx: &egui::Context, p: Palette) {
        if self.close_prompt {
            let response = egui::Modal::new(egui::Id::unique("close-choice"))
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .corner_radius(16)
                        .inner_margin(24),
                )
                .show(ctx, |ui| {
                    ui.set_width((ctx.content_rect().width() - 64.).clamp(220., 360.));
                    ui.heading(tr("Close window?"));
                    ui.add_space(12.);
                    if self.running() {
                        ui.label(tr(
                            "Keep sharing in the background, or stop the service and quit.",
                        ));
                        ui.add_space(12.);
                    }
                    ui.checkbox(&mut self.remember_close, tr("Remember my choice"));
                    ui.add_space(12.);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(tr("Cancel")).clicked() {
                            self.close_prompt = false;
                        }
                        if design::action(ui, tr("Keep running in background"), true, false)
                            .clicked()
                        {
                            self.keep_background(ctx);
                        }
                        if ui.button(tr("Stop and quit")).clicked() {
                            if self.remember_close {
                                self.close_action = super::settings::CloseAction::Exit;
                                self.save_preferences();
                            }
                            self.request_quit();
                        }
                    });
                });
            if response.should_close() {
                self.close_prompt = false;
            }
            return;
        }
        if let Some(confirmation) = self.state.as_ref().and_then(|s| s.confirmation) {
            let response = egui::Modal::new(egui::Id::unique("interrupt"))
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .corner_radius(16)
                        .inner_margin(24),
                )
                .show(ctx, |ui| {
                    ui.set_width((ctx.content_rect().width() - 64.).clamp(200., 340.));
                    ui.heading(tr("Stop sharing?"));
                    ui.add_space(8.);
                    ui.label(tr("Unfinished transfers will be interrupted."));
                    ui.add_space(16.);
                    ui.add_enabled_ui(self.pending.is_none(), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if design::action(ui, tr("Keep sharing"), false, false).clicked() {
                                self.send(SessionCommand::CancelInterrupt);
                            }
                            if design::action(
                                ui,
                                tr(if confirmation == share_host::Interrupt::Close {
                                    "Close app"
                                } else {
                                    "Stop now"
                                }),
                                true,
                                true,
                            )
                            .clicked()
                            {
                                self.send(SessionCommand::ConfirmInterrupt);
                            }
                        });
                    });
                });
            if response.should_close() && self.pending.is_none() {
                self.send(SessionCommand::CancelInterrupt);
            }
            return;
        }
        if let Some(url) = self.qr.clone() {
            let response = egui::Modal::new(egui::Id::unique("qr"))
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .corner_radius(16)
                        .inner_margin(24),
                )
                .show(ctx, |ui| {
                    let width = (ctx.content_rect().width() - 80.).clamp(200., 300.);
                    ui.set_width(width);
                    ui.heading(tr("QR code"));
                    ui.add_space(12.);
                    draw_qr(ui, &url, width);
                    ui.add(egui::Label::new(&url).wrap());
                    ui.add_space(12.);
                    ui.horizontal(|ui| {
                        if design::icon_button(ui, Icon::Clipboard, tr("Copy link"), p).clicked() {
                            self.copy(ui, url.clone());
                        }
                        if ui.button(tr("Done")).clicked() {
                            self.qr = None;
                        }
                    });
                });
            if response.should_close() {
                self.qr = None;
            }
            return;
        }
        if let Some(mut editor) = self.editor.take() {
            let mut done = false;
            let mut accepted = false;
            let key = matches!(editor, Editor::Key(_));
            let response = egui::Modal::new(egui::Id::unique("editor"))
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .corner_radius(16)
                        .inner_margin(24),
                )
                .show(ctx, |ui| {
                    ui.set_width((ctx.content_rect().width() - 80.).clamp(200., 400.));
                    ui.heading(tr(if key { "Access key" } else { "Edit path" }));
                    ui.add_space(12.);
                    let text = match &mut editor {
                        Editor::Folder(s) | Editor::Key(s) => s,
                    };
                    let response = ui.add(
                        egui::TextEdit::singleline(text)
                            .password(key)
                            .hint_text(tr("Optional"))
                            .desired_width(f32::INFINITY),
                    );
                    if self.editor_focus {
                        response.request_focus();
                        self.editor_focus = false;
                    }
                    ui.add_space(12.);
                    ui.horizontal(|ui| {
                        if ui.button(tr("Cancel")).clicked() {
                            done = true;
                        }
                        if design::action(ui, tr("Done"), true, false).clicked() {
                            accepted = true;
                            done = true;
                        }
                    });
                });
            if accepted {
                match &editor {
                    Editor::Folder(s) => {
                        self.folder = s.clone();
                        self.selected_files.clear();
                    }
                    Editor::Key(s) => {
                        self.key = s.clone();
                        if s.is_empty() {
                            self.permissions.delete = false;
                        }
                    }
                }
            }
            if !done && !response.should_close() {
                self.editor = Some(editor);
            } else {
                self.editor_focus = true;
            }
        }
    }
}

fn toggle_row(ui: &mut egui::Ui, label: &str, value: &mut bool, p: Palette) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            design::switch(ui, value, label, p);
        });
    });
}
fn empty(ui: &mut egui::Ui, p: Palette, title: &str, detail: &str) {
    ui.add_space(48.);
    ui.vertical_centered(|ui| {
        design::icon(ui, Icon::Activity, p.secondary, 36.);
        ui.add_space(12.);
        ui.label(RichText::new(title).size(18.).strong());
        ui.label(RichText::new(detail).color(p.secondary));
    });
}
