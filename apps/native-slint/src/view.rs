use crate::{AppWindow, CodeModule, EndpointRow, Labels, PermissionChip, Tr, TransferRow};
use share_host::{
    Interrupt, LinkKind, ProblemAction, ProblemReason, SessionCommand, SessionSnapshot,
    ShareEndpoint, SharingPermissions,
};
use share_http::{TransferKind, TransferRecord, TransferState};
use share_native_slint::{
    bridge::BridgeUpdate,
    diagnostics::{buffer_from_index, buffer_index, connections_from_index, ActivationTracker},
    folders::CommonFolder,
    presentation::{format_bytes, text, Locale, TextKey},
    qr::Symbol,
    updates::CommandCompletion,
};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{path::PathBuf, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pending {
    Start,
    ApplyPermissions,
    RequestStop,
    RequestClose,
    Confirm,
    Cancel,
    PublishText,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticAction {
    Enable,
    Apply,
    Restore,
    Run,
    Cancel,
    Close,
}

pub struct ViewState {
    pub locale: Locale,
    /// False while the language still follows the system preference.
    pub locale_chosen: bool,
    pub snapshot: Option<SessionSnapshot>,
    pub native_folder: Option<PathBuf>,
    pub selected_files: Vec<PathBuf>,
    pub shared_revision: Option<u64>,
    pub picker_ticket: u64,
    pub pending: CommandCompletion<Pending>,
    pub local_problem: Option<TextKey>,
    pub notice: Option<TextKey>,
    pub resources_ready: bool,
    pub common: Vec<(CommonFolder, PathBuf)>,
    pub diagnostic_pending: CommandCompletion<DiagnosticAction>,
    pub activations: ActivationTracker,
    pub diagnostic_local_problem: Option<TextKey>,
    pub enable_after_start: bool,
    rows: Rc<VecModel<TransferRow>>,
    row_ids: Vec<u64>,
    records: Vec<TransferRecord>,
    endpoints: Vec<ShareEndpoint>,
}

impl ViewState {
    pub fn new(
        locale: Locale,
        locale_chosen: bool,
        resources_ready: bool,
        common: Vec<(CommonFolder, PathBuf)>,
        ui: &AppWindow,
    ) -> Self {
        let rows = Rc::new(VecModel::default());
        ui.set_transfers(ModelRc::from(rows.clone()));
        Self {
            locale,
            locale_chosen,
            snapshot: None,
            native_folder: None,
            selected_files: Vec::new(),
            shared_revision: None,
            picker_ticket: 0,
            pending: CommandCompletion::default(),
            local_problem: None,
            notice: None,
            resources_ready,
            common,
            diagnostic_pending: CommandCompletion::default(),
            activations: ActivationTracker::default(),
            diagnostic_local_problem: None,
            enable_after_start: false,
            rows,
            row_ids: Vec::new(),
            records: Vec::new(),
            endpoints: Vec::new(),
        }
    }

    /// True only when a completed Start/Apply accepted the published policy.
    pub fn apply(&mut self, ui: &AppWindow, update: BridgeUpdate) -> bool {
        let snapshot = update.snapshot;
        let diagnostic_action = self
            .diagnostic_pending
            .finish_through(update.completed_command);
        ui.set_diagnostic_pending(self.diagnostic_pending.is_pending());
        let diagnostic_ok = snapshot.diagnostics.problem.is_none();
        if diagnostic_action.is_some() && diagnostic_ok {
            self.diagnostic_local_problem = None;
        }
        if !diagnostic_ok && diagnostic_action.is_some() {
            self.diagnostic_local_problem = match diagnostic_action {
                Some(DiagnosticAction::Enable) => Some(TextKey::DiagnosticEnableError),
                Some(DiagnosticAction::Apply | DiagnosticAction::Restore) => {
                    Some(TextKey::DiagnosticApplyError)
                }
                Some(DiagnosticAction::Close) => Some(TextKey::DiagnosticCloseError),
                Some(DiagnosticAction::Cancel)
                    if snapshot.diagnostics.problem.as_deref() != Some("Local test canceled") =>
                {
                    Some(TextKey::DiagnosticCancelError)
                }
                _ => None,
            };
        }
        if matches!(
            diagnostic_action,
            Some(DiagnosticAction::Enable | DiagnosticAction::Apply | DiagnosticAction::Restore)
        ) && diagnostic_ok
        {
            ui.set_diagnostic_buffer_index(buffer_index(snapshot.diagnostics.status.buffer_kib));
        }
        if diagnostic_action == Some(DiagnosticAction::Close)
            && diagnostic_ok
            && !snapshot.diagnostics.status.enabled
        {
            ui.set_diagnostics_visible(false);
            ui.set_diagnostic_path("".into());
            ui.set_diagnostic_buffer_index(buffer_index(
                snapshot.diagnostics.status.default_buffer_kib,
            ));
            ui.set_diagnostic_connections_index(0);
            self.enable_after_start = false;
        }
        let previous_revision = self
            .snapshot
            .as_ref()
            .and_then(|state| state.policy.as_ref())
            .map(|policy| policy.revision);
        let draft = Self::draft_permissions(ui);
        let previous_confirmation = self.snapshot.as_ref().and_then(|state| state.confirmation);
        let pending = self.pending.finish_through(update.completed_command);
        if pending == Some(Pending::PublishText) && snapshot.tools_problem.is_none() {
            self.shared_revision = snapshot.shared_text.as_ref().map(|text| text.revision);
        }
        let was_running = ui.get_running();
        ui.set_running(snapshot.host.running);
        if was_running && !ui.get_running() {
            ui.set_diagnostic_buffer_index(buffer_index(
                snapshot.diagnostics.status.default_buffer_kib,
            ));
            self.diagnostic_local_problem = None;
        }
        ui.set_busy(self.pending.is_pending());
        if pending.is_some() {
            ui.set_applying_permissions(false);
        }
        ui.set_confirming(snapshot.confirmation.is_some());
        ui.set_closing(snapshot.confirmation == Some(Interrupt::Close));
        if snapshot.confirmation.is_some() && previous_confirmation.is_none() {
            ui.invoke_show_confirmation();
        } else if snapshot.confirmation.is_none() && previous_confirmation.is_some() {
            ui.invoke_hide_confirmation();
        }
        self.snapshot = Some(snapshot);
        let accepted = match pending {
            Some(Pending::Start) => ui.get_running(),
            Some(Pending::ApplyPermissions) => self.snapshot.as_ref().is_some_and(|snapshot| {
                snapshot.host.running
                    && snapshot.confirmation.is_none()
                    && !snapshot
                        .problem
                        .as_ref()
                        .is_some_and(|problem| problem.action == ProblemAction::Permissions)
                    && snapshot.policy.as_ref().is_some_and(|policy| {
                        previous_revision.is_some_and(|revision| policy.revision > revision)
                            && policy.permissions.upload == draft.upload
                            && policy.permissions.manage == draft.manage
                            && policy.permissions.rename == draft.rename
                            && policy.permissions.delete == draft.delete
                    })
            }),
            _ => false,
        };
        let accepted = accepted
            && self
                .snapshot
                .as_ref()
                .is_some_and(|snapshot| snapshot.policy.is_some());
        if pending == Some(Pending::Start) && ui.get_running() && ui.get_diagnostics_visible() {
            self.enable_after_start = true;
        }
        if pending == Some(Pending::Start) && ui.get_running() {
            ui.invoke_connection_enter();
        }
        if accepted {
            let policy = self
                .snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.policy.as_ref())
                .unwrap();
            Self::set_draft_permissions(
                ui,
                SharingPermissions {
                    upload: policy.permissions.upload,
                    manage: policy.permissions.manage,
                    rename: policy.permissions.rename,
                    delete: policy.permissions.delete,
                },
            );
            if pending == Some(Pending::ApplyPermissions) {
                self.local_problem = None;
                self.notice = Some(TextKey::PermissionsApplied);
            }
        }
        self.render(ui, false);
        // Only the completion of the user's action owns a focus handoff.
        // Passive progress and locale/theme changes preserve the current focus.
        match pending {
            Some(Pending::Start) if ui.get_running() => ui.invoke_focus_stop(),
            Some(Pending::Start | Pending::Confirm) if !ui.get_running() => ui.invoke_focus_start(),
            Some(Pending::Cancel) if ui.get_running() => ui.invoke_focus_stop(),
            Some(Pending::ApplyPermissions) if accepted => ui.invoke_focus_stop(),
            Some(Pending::ApplyPermissions)
                if ui.get_running() && !ui.get_interaction_blocked() =>
            {
                ui.invoke_focus_apply()
            }
            _ => {}
        }
        if diagnostic_action == Some(DiagnosticAction::Close)
            && !ui.get_interaction_blocked()
            && pending.is_none()
            && !self.pending.is_pending()
        {
            if !ui.get_diagnostics_visible() {
                ui.invoke_focus_brand();
            } else {
                ui.invoke_focus_diagnostic_close();
            }
        } else if matches!(
            diagnostic_action,
            Some(DiagnosticAction::Apply | DiagnosticAction::Restore | DiagnosticAction::Cancel)
        ) && !ui.get_interaction_blocked()
            && ui.get_running()
            && ui.get_diagnostics_visible()
            && pending.is_none()
            && !self.pending.is_pending()
        {
            if ui.get_diagnostic_running() || ui.get_diagnostic_path().is_empty() {
                ui.invoke_focus_diagnostic_close();
            } else {
                ui.invoke_focus_diagnostic_run();
            }
        }
        accepted
    }

    pub fn activate_brand(&mut self, ui: &AppWindow, now: std::time::Instant) -> bool {
        if !ui.get_ready()
            || ui.get_busy()
            || ui.get_interaction_blocked()
            || self.pending.is_pending()
            || self.diagnostic_pending.is_pending()
        {
            return false;
        }
        if !self.activations.activate(now) {
            return false;
        }
        if !ui.get_diagnostics_visible() {
            ui.set_diagnostics_visible(true);
            self.diagnostic_local_problem = None;
            ui.invoke_focus_diagnostics();
        }
        true
    }

    pub fn diagnostic_command(
        &self,
        ui: &AppWindow,
        action: DiagnosticAction,
    ) -> Option<SessionCommand> {
        let snapshot = self.snapshot.as_ref()?;
        if !ui.get_diagnostics_visible()
            || snapshot.exit_ready
            || snapshot.confirmation.is_some()
            || ui.get_busy()
            || ui.get_interaction_blocked()
            || self.pending.is_pending()
            || self.diagnostic_pending.is_pending()
        {
            return None;
        }
        if action == DiagnosticAction::Close {
            return Some(SessionCommand::SetDiagnosticMode(false));
        }
        if !snapshot.host.running {
            return None;
        }
        let status = &snapshot.diagnostics.status;
        if action == DiagnosticAction::Enable {
            return (!status.enabled).then_some(SessionCommand::SetDiagnosticMode(true));
        }
        if action == DiagnosticAction::Cancel {
            return status
                .running
                .then_some(SessionCommand::CancelDiagnosticTest);
        }
        if !status.enabled || status.running {
            return None;
        }
        Some(match action {
            DiagnosticAction::Apply => SessionCommand::SetDownloadBuffer(buffer_from_index(
                ui.get_diagnostic_buffer_index(),
            )?),
            DiagnosticAction::Restore => SessionCommand::ResetDiagnosticSettings,
            DiagnosticAction::Run => {
                let path = ui.get_diagnostic_path().to_string();
                if path.is_empty() || path.len() > 4096 {
                    return None;
                }
                SessionCommand::RunDiagnosticTest {
                    path,
                    connections: connections_from_index(ui.get_diagnostic_connections_index())?,
                }
            }
            _ => return None,
        })
    }

    pub fn render_diagnostics(&self, ui: &AppWindow) {
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        ui.set_access_records(ModelRc::new(VecModel::from(
            snapshot
                .access
                .iter()
                .rev()
                .map(|record| {
                    format!(
                        "{}  {}  {}  {}",
                        record.peer.as_deref().unwrap_or("—"),
                        record.method,
                        record.route,
                        record.status
                    )
                    .into()
                })
                .collect::<Vec<slint::SharedString>>(),
        )));
        let diagnostics = &snapshot.diagnostics;
        ui.set_diagnostic_current_buffer(
            text(self.locale, TextKey::DiagnosticCurrentBuffer)
                .replace("{buffer}", &diagnostics.status.buffer_kib.to_string())
                .into(),
        );
        ui.set_diagnostic_enabled(diagnostics.status.enabled && snapshot.host.running);
        ui.set_diagnostic_running(diagnostics.status.running && snapshot.host.running);
        let status = if let Some(key) = self.diagnostic_local_problem {
            text(self.locale, key)
        } else if !snapshot.host.running {
            ""
        } else {
            diagnostics
                .problem
                .as_deref()
                .map(|detail| share_native_slint::diagnostics::problem(self.locale, detail))
                .unwrap_or("")
        };
        ui.set_diagnostic_status(status.into());
        let report = diagnostics.status.result.as_ref().filter(|report| {
            snapshot.host.running
                && ui.get_diagnostics_visible()
                && report.duration_ms.is_finite()
                && report.duration_ms >= 0.0
                && report.mib_per_second.is_finite()
                && report.mib_per_second >= 0.0
        });
        ui.set_diagnostic_bytes(
            report
                .map(|r| r.bytes.to_string())
                .unwrap_or_default()
                .into(),
        );
        ui.set_diagnostic_duration(
            report
                .map(|r| format!("{:.1} ms", r.duration_ms))
                .unwrap_or_default()
                .into(),
        );
        ui.set_diagnostic_throughput(
            report
                .map(|r| format!("{:.2} MiB/s", r.mib_per_second))
                .unwrap_or_default()
                .into(),
        );
        ui.set_diagnostic_sample(
            report
                .map(|r| match self.locale {
                    Locale::English => format!(
                        "{} KiB buffer with {} connections",
                        r.buffer_kib, r.connections
                    ),
                    Locale::Simplified => {
                        format!("{} KiB 缓冲区，{} 个连接", r.buffer_kib, r.connections)
                    }
                    Locale::Traditional => {
                        format!("{} KiB 緩衝區，{} 個連線", r.buffer_kib, r.connections)
                    }
                })
                .unwrap_or_default()
                .into(),
        );
    }

    pub fn draft_permissions(ui: &AppWindow) -> SharingPermissions {
        SharingPermissions {
            upload: ui.get_draft_upload(),
            manage: ui.get_draft_manage(),
            rename: ui.get_draft_rename(),
            delete: ui.get_draft_delete(),
        }
    }

    pub fn set_draft_permissions(ui: &AppWindow, permissions: SharingPermissions) {
        ui.set_draft_upload(permissions.upload);
        ui.set_draft_manage(permissions.manage);
        ui.set_draft_rename(permissions.rename);
        ui.set_draft_delete(permissions.delete);
    }

    /// The native action boundary also excludes stale, busy and interrupted UI.
    pub fn permissions_command(&self, ui: &AppWindow) -> Option<SessionCommand> {
        let snapshot = self.snapshot.as_ref()?;
        if !snapshot.host.running
            || snapshot.confirmation.is_some()
            || snapshot.exit_ready
            || self.pending.is_pending()
            || ui.get_busy()
            || ui.get_interaction_blocked()
            || !ui.get_permissions_dirty()
        {
            return None;
        }
        let policy = snapshot.policy.as_ref()?;
        Some(SessionCommand::UpdatePermissions {
            expected_revision: policy.revision,
            permissions: Self::draft_permissions(ui),
        })
    }

    pub fn render(&mut self, ui: &AppWindow, force_locale: bool) {
        self.render_diagnostics(ui);
        let locale = self.locale;
        if force_locale {
            ui.global::<Tr>().set_l(labels(locale));
            ui.set_quick_folders(ModelRc::new(VecModel::from(
                self.common
                    .iter()
                    .map(|(folder, _)| {
                        text(
                            locale,
                            match folder {
                                CommonFolder::Home => TextKey::Home,
                                CommonFolder::Desktop => TextKey::Desktop,
                                CommonFolder::Documents => TextKey::Documents,
                                CommonFolder::Downloads => TextKey::Downloads,
                            },
                        )
                        .into()
                    })
                    .collect::<Vec<slint::SharedString>>(),
            )));
        }
        ui.set_locale_index(locale.index());
        ui.set_resources_ready(self.resources_ready);
        let problem = if !self.resources_ready {
            Some(TextKey::ErrorAssets)
        } else {
            self.local_problem.or_else(|| {
                let problem = self.snapshot.as_ref()?.problem.as_ref()?;
                Some(match (problem.action, problem.reason) {
                    (ProblemAction::Permissions, _) | (_, ProblemReason::Policy) => {
                        TextKey::ErrorPermissions
                    }
                    (ProblemAction::Stop, _) => TextKey::ErrorStop,
                    (ProblemAction::SelectRoot, _) | (_, ProblemReason::Folder) => {
                        TextKey::ErrorSelect
                    }
                    (_, ProblemReason::Resources) => TextKey::ErrorResources,
                    (_, ProblemReason::Key) => TextKey::ErrorKey,
                    (_, ProblemReason::PortInUse) => TextKey::ErrorPortInUse,
                    (_, ProblemReason::Port) => TextKey::ErrorPortUnavailable,
                    (_, ProblemReason::Other) => TextKey::ErrorStart,
                })
            })
        };
        ui.set_problem(
            problem
                .map(|key| text(locale, key))
                .unwrap_or_default()
                .into(),
        );
        ui.set_notice(
            self.notice
                .map(|key| text(locale, key))
                .unwrap_or_default()
                .into(),
        );
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        ui.set_shared_folder(snapshot.host.root.clone().unwrap_or_default().into());
        ui.set_shared_current(
            snapshot
                .shared_text
                .as_ref()
                .map(|text| text.text.clone())
                .unwrap_or_default()
                .into(),
        );
        ui.set_tools_problem(snapshot.tools_problem.clone().unwrap_or_default().into());
        if snapshot.shared_text.is_none() {
            ui.set_tools_page(false);
            ui.set_shared_draft("".into());
            self.shared_revision = None;
        }
        let settings = snapshot.host.active_settings.as_ref();
        let policy = snapshot.policy.as_ref();
        let uploads = policy.is_some_and(|policy| policy.permissions.upload);
        let manage = policy.is_some_and(|policy| policy.permissions.manage);
        let rename = policy.is_some_and(|policy| policy.permissions.rename);
        let delete = policy.is_some_and(|policy| policy.permissions.delete);
        ui.set_actual_upload(uploads);
        ui.set_actual_manage(manage);
        ui.set_actual_rename(rename);
        ui.set_actual_delete(delete);
        ui.set_configured_key(policy.is_some_and(|policy| policy.auth_required));
        if !snapshot.host.running && ui.get_key().is_empty() {
            ui.set_draft_delete(false);
        }
        let chip = |key, on: bool| PermissionChip {
            text: text(locale, key).into(),
            state: text(
                locale,
                if on {
                    TextKey::Allowed
                } else {
                    TextKey::NotAllowed
                },
            )
            .into(),
            on,
        };
        ui.set_permissions(ModelRc::new(VecModel::from(vec![
            chip(
                TextKey::PermBrowse,
                policy.is_some_and(|policy| policy.permissions.list && policy.permissions.download),
            ),
            chip(TextKey::PermUpload, uploads),
            chip(TextKey::PermManage, manage),
            chip(TextKey::PermRename, rename),
            chip(TextKey::PermDelete, delete),
        ])));
        ui.set_access_summary(
            settings
                .map(|settings| {
                    format!(
                        "{} · {} {}",
                        text(
                            locale,
                            if settings.auth_required {
                                TextKey::Protected
                            } else {
                                TextKey::Public
                            }
                        ),
                        text(locale, TextKey::Port),
                        settings.port
                    )
                })
                .unwrap_or_default()
                .into(),
        );
        if force_locale || snapshot.endpoints != self.endpoints {
            let selected = ui.get_selected_address();
            let index = snapshot
                .endpoints
                .iter()
                .position(|endpoint| endpoint.url == selected.as_str())
                .unwrap_or(0);
            ui.set_endpoints(ModelRc::new(VecModel::from(
                snapshot
                    .endpoints
                    .iter()
                    .map(|endpoint| EndpointRow {
                        url: endpoint.url.clone().into(),
                        title: endpoint_title(locale, endpoint).into(),
                    })
                    .collect::<Vec<_>>(),
            )));
            self.endpoints = snapshot.endpoints.clone();
            self.select_endpoint(ui, index as i32);
        }
        // Keep the virtualized model alive across progress, theme and locale
        // changes. Only a changed receipt or language replaces that row's data.
        let records: Vec<_> = snapshot.transfers.records.iter().rev().cloned().collect();
        let ids: Vec<_> = records.iter().map(|record| record.id).collect();
        if ids != self.row_ids {
            self.rows.set_vec(
                records
                    .iter()
                    .map(|record| transfer_row(locale, record))
                    .collect::<Vec<_>>(),
            );
            self.row_ids = ids;
        } else {
            for (index, record) in records.iter().enumerate() {
                if force_locale || self.records.get(index) != Some(record) {
                    self.rows.set_row_data(index, transfer_row(locale, record));
                }
            }
        }
        self.records = records;
    }

    /// Show one address: its words, its connection and its scannable code.
    pub fn select_endpoint(&self, ui: &AppWindow, index: i32) {
        let index = usize::try_from(index)
            .unwrap_or(0)
            .min(self.endpoints.len().saturating_sub(1));
        let endpoint = self.endpoints.get(index);
        let url = endpoint.map(|endpoint| endpoint.url.as_str()).unwrap_or("");
        ui.set_endpoint_index(index as i32);
        ui.set_selected_address(url.into());
        let tools_port = self
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.host.active_settings.as_ref())
            .filter(|settings| settings.tools)
            .and_then(|settings| settings.tools_port);
        ui.set_tools_address(
            tools_port
                .and_then(|port| {
                    url.rsplit_once(':')
                        .map(|(host, _)| format!("{host}:{port}/?view=tools"))
                })
                .unwrap_or_default()
                .into(),
        );
        ui.set_selected_title(
            endpoint
                .map(|endpoint| endpoint_title(self.locale, endpoint))
                .unwrap_or_default()
                .into(),
        );
        ui.set_local_only(endpoint.is_some_and(|endpoint| endpoint.kind == LinkKind::Loopback));
        let network = self
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.host.active_settings.as_ref())
            .is_some_and(|settings| settings.network);
        ui.set_lan_missing(network && self.endpoints.len() == 1);
        let symbol = endpoint.and_then(|endpoint| Symbol::encode(&endpoint.url));
        ui.set_code_side(symbol.as_ref().map(Symbol::size).unwrap_or(0));
        ui.set_code_modules(ModelRc::new(VecModel::from(
            symbol
                .map(|symbol| symbol.data_modules())
                .unwrap_or_default()
                .into_iter()
                .map(|module| CodeModule {
                    x: module.x,
                    y: module.y,
                })
                .collect::<Vec<_>>(),
        )));
    }

    /// Display another endpoint code without changing the preferred connection.
    pub fn show_endpoint_code(&self, ui: &AppWindow, index: i32) {
        if ui.get_interaction_blocked() || !ui.get_running() {
            return;
        }
        let Some(endpoint) = usize::try_from(index)
            .ok()
            .and_then(|index| self.endpoints.get(index))
        else {
            return;
        };
        let Some(symbol) = Symbol::encode(&endpoint.url) else {
            return;
        };
        ui.set_qr_address(endpoint.url.clone().into());
        ui.set_code_origin_index(index);
        ui.set_qr_side(symbol.size());
        ui.set_qr_modules(ModelRc::new(VecModel::from(
            symbol
                .data_modules()
                .into_iter()
                .map(|module| CodeModule {
                    x: module.x,
                    y: module.y,
                })
                .collect::<Vec<_>>(),
        )));
        ui.invoke_show_qr();
    }

    pub fn invalidate_picker(&mut self) {
        self.picker_ticket = self.picker_ticket.wrapping_add(1);
        self.native_folder = None;
    }

    pub fn error(&mut self, ui: &AppWindow, key: TextKey) {
        self.local_problem = Some(key);
        self.notice = None;
        ui.set_busy(self.pending.is_pending());
        self.render(ui, false);
    }
}

/// The connection in words, with the platform interface name when known.
fn endpoint_title(locale: Locale, endpoint: &ShareEndpoint) -> String {
    let kind = text(
        locale,
        match endpoint.kind {
            LinkKind::Wifi => TextKey::LinkWifi,
            LinkKind::Wired => TextKey::LinkWired,
            LinkKind::Unknown => TextKey::LinkUnknown,
            LinkKind::Virtual => TextKey::LinkVirtual,
            LinkKind::Loopback => TextKey::LinkLoopback,
        },
    );
    if endpoint.interface.is_empty() {
        kind.to_owned()
    } else {
        format!("{kind} · {}", endpoint.interface)
    }
}

fn transfer_row(locale: Locale, record: &TransferRecord) -> TransferRow {
    let kind = match record.kind {
        TransferKind::Upload => TextKey::UploadKind,
        TransferKind::Download => TextKey::DownloadKind,
        TransferKind::Copy => TextKey::CopyKind,
    };
    let state = match record.state {
        TransferState::Active => TextKey::Active,
        TransferState::Published => TextKey::Published,
        TransferState::Served => TextKey::Served,
        TransferState::Interrupted => TextKey::Interrupted,
        TransferState::Failed => TextKey::Failed,
    };
    let accounting = if record.kind == TransferKind::Copy && record.total.is_none() {
        text(locale, TextKey::NoAccounting).to_owned()
    } else if let Some(total) = record.total.filter(|total| *total != record.bytes) {
        format!("{} / {}", format_bytes(record.bytes), format_bytes(total))
    } else {
        format_bytes(record.bytes)
    };
    TransferRow {
        path: record.path.clone().into(),
        kind: text(locale, kind).into(),
        state: text(locale, state).into(),
        accounting: accounting.into(),
        active: record.state == TransferState::Active,
        failed: matches!(
            record.state,
            TransferState::Interrupted | TransferState::Failed
        ),
        progress: record
            .total
            .filter(|total| *total != 0)
            .map(|total| (record.bytes as f64 / total as f64).clamp(0.0, 1.0) as f32)
            .unwrap_or(0.0),
        known_total: record.total.is_some(),
    }
}

fn labels(locale: Locale) -> Labels {
    macro_rules! fields {
        ($($field:ident: $key:ident),+ $(,)?) => {
            Labels { $($field: text(locale, TextKey::$key).into()),+ }
        };
    }
    fields! {
        common_folders: CommonFolders, share_folder: ShareFolder, intro: Intro, folder: Folder, choose_folder: ChooseFolder,
        folder_placeholder: FolderPlaceholder, home: Home, desktop: Desktop, documents: Documents,
        downloads: Downloads, access: Access, readonly: ReadOnly, readonly_detail: ReadOnlyDetail,
        uploadable: Uploadable, uploadable_detail: UploadableDetail, manageable: Manageable,
        manageable_detail: ManageableDetail, key: Key, key_hint: KeyHint,
        key_placeholder: KeyPlaceholder, show_key: ShowKey, hide_key: HideKey,
        advanced: Advanced, network: Network, port: Port, port_hint: PortHint, start: Start,
        stop: Stop, busy: Busy, running: Running, stopped: Stopped,
        sharing_folder: SharingFolder, stop_hint: StopHint, scan: Scan, code: Code,
        address: Address, copy_address: CopyAddress, open_browser: OpenBrowser,
        switch_connection: SwitchConnection, local_only_note: LocalOnlyNote, no_lan: NoLan,
        current_permissions: CurrentPermissions, step_choose: StepChoose, step_start: StepStart,
        step_scan: StepScan, confirm_stop: ConfirmStop, confirm_close: ConfirmClose,
        confirm_message: ConfirmMessage, cancel: Cancel, confirm: Confirm, transfers: Transfers,
        transfer_hint: TransferHint, no_transfers: NoTransfers, about: About,
        close_about: CloseAbout, preview: Preview, language: Language, theme: Theme,
        evergreen: Evergreen, tangerine: Tangerine, ocean: Ocean, berry: Berry,
        appearance: Appearance, follow_system: FollowSystem, light: Light, dark: Dark,
        opening: Opening, cut: CutText, copy: CopyText, paste: PasteText, select_all: SelectAll,
        perm_upload: PermUpload, perm_manage: PermManage, perm_rename: PermRename,
        perm_delete: PermDelete, delete_key_hint: DeleteKeyHint, permission_timing: PermissionTiming,
        apply_permissions: ApplyPermissions, applying_permissions: ApplyingPermissions,
        connection_heading: ConnectionHeading, no_address: NoAddress, key_short_hint: KeyShortHint, custom_permissions: CustomPermissions, custom_permissions_detail: CustomPermissionsDetail, permissions_browser_hint: PermissionsBrowserHint, diagnostics: Diagnostics, diagnostic_close: DiagnosticClose, diagnostic_stopped: DiagnosticStopped, diagnostic_buffer: DiagnosticBuffer, diagnostic_connections: DiagnosticConnections, diagnostic_path: DiagnosticPath, diagnostic_path_hint: DiagnosticPathHint, diagnostic_apply: DiagnosticApply, diagnostic_restore: DiagnosticRestore, diagnostic_run: DiagnosticRun, diagnostic_running: DiagnosticRunning, diagnostic_cancel: DiagnosticCancel, diagnostic_temporary: DiagnosticTemporary, diagnostic_boundary: DiagnosticBoundary, diagnostic_bytes: DiagnosticBytes, diagnostic_duration: DiagnosticDuration, diagnostic_throughput: DiagnosticThroughput,
    }
}
