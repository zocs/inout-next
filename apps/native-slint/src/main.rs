#![cfg(not(target_os = "android"))]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod view;

use share_domain::Product;
use share_host::{HostController, SessionCommand, StartOptions};
use share_native_slint::{
    branding::wordmark,
    bridge::{Bridge, BridgeHandle, BridgeUpdate},
    folders,
    input_clipboard::InputClipboardPlatform,
    preferences::{self, Preferences},
    presentation::{parse_port, text, Access, Locale, TextKey},
    updates::Latest,
    web,
};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use view::{DiagnosticAction, Pending, ViewState};

slint::include_modules!();

struct PickerReply {
    ticket: u64,
    path: Option<PathBuf>,
    files: Option<Vec<PathBuf>>,
}

fn send(
    handle: &BridgeHandle,
    ui: &AppWindow,
    state: &mut ViewState,
    command: SessionCommand,
    action: Pending,
) {
    match handle.send(command) {
        Ok(id) => {
            state.pending.begin(id, action);
            ui.set_busy(true);
            ui.set_applying_permissions(action == Pending::ApplyPermissions);
        }
        Err(_) => state.error(ui, TextKey::ErrorCommand),
    }
}

fn send_diagnostic(
    handle: &BridgeHandle,
    ui: &AppWindow,
    state: &mut ViewState,
    action: DiagnosticAction,
) {
    if action == DiagnosticAction::Run && ui.get_diagnostic_path().len() > 4096 {
        state.diagnostic_local_problem = Some(TextKey::DiagnosticPathError);
        state.render_diagnostics(ui);
        return;
    }
    let Some(command) = state.diagnostic_command(ui, action) else {
        return;
    };
    if action == DiagnosticAction::Close {
        state.enable_after_start = false;
    }
    match handle.send(command) {
        Ok(id) => {
            state.diagnostic_pending.begin(id, action);
            ui.set_diagnostic_pending(true);
        }
        Err(_) => {
            state.diagnostic_local_problem = Some(match action {
                DiagnosticAction::Enable => TextKey::DiagnosticEnableError,
                DiagnosticAction::Apply | DiagnosticAction::Restore => {
                    TextKey::DiagnosticApplyError
                }
                DiagnosticAction::Cancel => TextKey::DiagnosticCancelError,
                DiagnosticAction::Close => TextKey::DiagnosticCloseError,
                DiagnosticAction::Run => TextKey::DiagnosticFailure,
            });
            state.render_diagnostics(ui);
        }
    }
}

/// Save presentation choices and setup drafts. The access key is never saved,
/// and a failed write leaves this session's choices in effect.
fn remember(ui: &AppWindow, state: &ViewState, path: Option<&Path>) {
    let Some(path) = path else {
        return;
    };
    let theme = ui.global::<Theme>();
    let _ = Preferences {
        locale: state.locale_chosen.then_some(state.locale),
        accent: theme.get_accent_index(),
        appearance: theme.get_appearance(),
        folder: ui.get_folder().to_string(),
        port: ui.get_port().to_string(),
        network: ui.get_network(),
        access: Access::from_index(ui.get_access_index()),
        permissions: Some(ViewState::draft_permissions(ui)),
        close_to_background: ui.get_close_to_background(),
    }
    .save(path);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let started = Instant::now();
    let trace = std::env::var_os("INOUT_NATIVE_TRACE").is_some_and(|value| value == "1");
    let product = Product::default();
    let preferences_path = preferences::location(&product.application_id);
    let saved = preferences_path
        .as_deref()
        .map(Preferences::load)
        .unwrap_or_default();
    let locale = saved.locale.unwrap_or_else(|| {
        sys_locale::get_locales()
            .find_map(|tag| Locale::from_tag(&tag))
            .unwrap_or(Locale::English)
    });
    // Pages compiled into the executable need no folder beside it, so any
    // folder can be shared, including one that contains this application.
    let (host, resources_ready) = match web::bundle() {
        Some(bundle) => (HostController::new_embedded(bundle), true),
        None => {
            let resources = std::env::current_exe()?
                .parent()
                .ok_or_else(|| std::io::Error::other("Executable directory unavailable"))?
                .to_path_buf();
            let fallback = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/out");
            let resolved = share_host::resolve_web_dir(&resources, Some(&fallback));
            let ready = resolved.is_ok();
            (
                HostController::new(resolved.unwrap_or_else(|_| resources.join("web"))),
                ready,
            )
        }
    };
    let host = host.with_live_permissions();
    let backend = i_slint_backend_selector::create_backend()?;
    slint::platform::set_platform(Box::new(InputClipboardPlatform::new(backend)))?;
    let ui = AppWindow::new()?;
    ui.set_close_to_background(saved.close_to_background);
    // Read before the first frame. Detecting the OS motion policy is a
    // separate native adapter.
    let reduce_motion =
        std::env::var_os("INOUT_NATIVE_REDUCE_MOTION").is_some_and(|value| value == "1");
    {
        let theme = ui.global::<Theme>();
        theme.set_reduce_motion(reduce_motion);
        theme.set_accent_index(saved.accent);
        theme.set_appearance(saved.appearance);
    }
    let initial_folder = if saved.folder.is_empty() {
        folders::detect()
            .into_iter()
            .find(|(kind, _)| *kind == folders::CommonFolder::Downloads)
            .map(|(_, path)| path.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        saved.folder.clone()
    };
    ui.set_folder(initial_folder.into());
    ui.set_port(saved.port.clone().into());
    ui.set_network(saved.network);
    ui.set_access_index(saved.access.index());
    ViewState::set_draft_permissions(&ui, saved.permissions_for_key(false));
    ui.set_product_name(product.name.clone().into());
    ui.set_product_version(product.version.into());
    ui.set_product_description(product.description.into());
    if let Some(mark) = wordmark(&product.name) {
        ui.set_wordmark_columns(mark.columns);
        ui.set_wordmark_dots(ModelRc::new(VecModel::from(
            mark.dots
                .into_iter()
                .map(|dot| MatrixDot { x: dot.x, y: dot.y })
                .collect::<Vec<_>>(),
        )));
    }
    let state = Rc::new(RefCell::new(ViewState::new(
        locale,
        saved.locale.is_some(),
        resources_ready,
        folders::detect(),
        &ui,
    )));
    let preferences_path: Rc<Option<PathBuf>> = Rc::new(preferences_path);
    state.borrow_mut().render(&ui, true);
    let updates = Arc::new(Latest::<BridgeUpdate>::default());
    let ready = Arc::new(AtomicBool::new(false));
    let opening = Rc::new(slint::Timer::default());

    if trace {
        let ready_for_render = ready.clone();
        let mut first_render = false;
        let mut first_ready_render = false;
        let notifier = ui.window().set_rendering_notifier(move |stage, _| {
            if matches!(stage, slint::RenderingState::AfterRendering) {
                if !first_render {
                    first_render = true;
                    eprintln!(
                        "native-first-render-callback-before-presentation elapsed_ms={:.3}",
                        started.elapsed().as_secs_f64() * 1000.0
                    );
                }
                if ready_for_render.load(Ordering::Relaxed) && !first_ready_render {
                    first_ready_render = true;
                    eprintln!(
                        "native-ready-render-callback-before-presentation elapsed_ms={:.3}",
                        started.elapsed().as_secs_f64() * 1000.0
                    );
                }
            }
        });
        eprintln!("native-render-notifier supported={}", notifier.is_ok());
    }

    let weak = ui.as_weak();
    let sink_updates = updates.clone();
    let bridge = Bridge::spawn(host, move |snapshot| {
        if sink_updates.push(snapshot)
            && weak
                .upgrade_in_event_loop(|ui| ui.invoke_refresh())
                .is_err()
        {
            sink_updates.discard();
        }
    })?;
    let handle = bridge.handle();

    {
        let weak = ui.as_weak();
        let state = state.clone();
        let opening = opening.clone();
        let ready = ready.clone();
        let preferences = preferences_path.clone();
        let handle = handle.clone();
        ui.on_refresh(move || {
            let (Some(ui), Some(update)) = (weak.upgrade(), updates.take()) else {
                return;
            };
            let exit = update.snapshot.exit_ready;
            let accepted = state.borrow_mut().apply(&ui, update);
            if state.borrow().enable_after_start {
                state.borrow_mut().enable_after_start = false;
                send_diagnostic(
                    &handle,
                    &ui,
                    &mut state.borrow_mut(),
                    DiagnosticAction::Enable,
                );
            }
            if accepted {
                remember(&ui, &state.borrow(), preferences.as_deref());
            }
            if !ready.swap(true, Ordering::Relaxed) {
                ui.set_ready(true);
                ui.set_opening_opacity(0.0);
                if trace {
                    eprintln!(
                        "native-host-ready-callback elapsed_ms={:.3}",
                        started.elapsed().as_secs_f64() * 1000.0
                    );
                }
                if reduce_motion {
                    ui.set_opening_visible(false);
                } else {
                    let weak = ui.as_weak();
                    opening.start(
                        slint::TimerMode::SingleShot,
                        Duration::from_millis(180),
                        move || {
                            if let Some(ui) = weak.upgrade() {
                                ui.set_opening_visible(false);
                            }
                        },
                    );
                }
            }
            if exit {
                let _ = slint::quit_event_loop();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        ui.on_brand_activated(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state.borrow_mut();
            if state.activate_brand(&ui, Instant::now()) {
                send_diagnostic(&handle, &ui, &mut state, DiagnosticAction::Enable);
            }
        });
    }
    for action in [
        DiagnosticAction::Apply,
        DiagnosticAction::Restore,
        DiagnosticAction::Run,
        DiagnosticAction::Cancel,
        DiagnosticAction::Close,
    ] {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        let callback = move || {
            if let Some(ui) = weak.upgrade() {
                send_diagnostic(&handle, &ui, &mut state.borrow_mut(), action);
            }
        };
        match action {
            DiagnosticAction::Apply => ui.on_diagnostic_apply(callback),
            DiagnosticAction::Restore => ui.on_diagnostic_restore(callback),
            DiagnosticAction::Run => ui.on_diagnostic_run(callback),
            DiagnosticAction::Cancel => ui.on_diagnostic_cancel(callback),
            DiagnosticAction::Close => ui.on_diagnostic_close(callback),
            _ => unreachable!(),
        }
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        let preferences = preferences_path.clone();
        ui.on_start_sharing(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state.borrow_mut();
            if ui.get_running()
                || ui.get_settings_page()
                || ui.get_tools_page()
                || ui.get_interaction_blocked()
                || ui.get_busy()
                || ui.get_confirming()
                || state.pending.is_pending()
            {
                return;
            }
            let Ok(port) = parse_port(&ui.get_port()) else {
                state.error(&ui, TextKey::ErrorPort);
                return;
            };
            let display = ui.get_folder();
            let root = state
                .native_folder
                .as_ref()
                .filter(|path| path.to_string_lossy() == display.as_str())
                .cloned()
                .unwrap_or_else(|| folders::expand(display.as_str(), folders::home().as_deref()));
            state.picker_ticket = state.picker_ticket.wrapping_add(1);
            let key = ui.get_key();
            let permissions = ViewState::draft_permissions(&ui);
            let options = StartOptions {
                tools_port: None,
                tools: ui.get_tools_enabled(),
                network: ui.get_network(),
                port,
                uploads: permissions.upload,
                manage: permissions.manage,
                key: (!key.is_empty()).then(|| key.to_string()),
            };
            remember(&ui, &state, preferences.as_deref());
            state.local_problem = None;
            state.notice = None;
            let command = if state.selected_files.is_empty() {
                SessionCommand::StartWithPermissions {
                    root,
                    options,
                    permissions,
                }
            } else {
                SessionCommand::StartWithFiles {
                    files: state.selected_files.clone(),
                    options,
                }
            };
            send(&handle, &ui, &mut state, command, Pending::Start);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        ui.on_apply_permissions(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state.borrow_mut();
            let Some(command) = state.permissions_command(&ui) else {
                return;
            };
            state.local_problem = None;
            state.notice = None;
            send(&handle, &ui, &mut state, command, Pending::ApplyPermissions);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        ui.on_stop_sharing(move || {
            if let Some(ui) = weak.upgrade() {
                let mut state = state.borrow_mut();
                if !ui.get_running()
                    || ui.get_busy()
                    || ui.get_confirming()
                    || state.pending.is_pending()
                {
                    return;
                }
                state.local_problem = None;
                state.notice = None;
                send(
                    &handle,
                    &ui,
                    &mut state,
                    SessionCommand::RequestStop,
                    Pending::RequestStop,
                );
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        ui.window().on_close_requested(move || {
            if let Some(ui) = weak.upgrade() {
                if ui.get_close_to_background() && ui.get_status_available() && !ui.get_confirming()
                {
                    ui.window().set_minimized(true);
                    return slint::CloseRequestResponse::KeepWindowShown;
                }
                ui.invoke_hide_about();
                let mut state = state.borrow_mut();
                state.picker_ticket = state.picker_ticket.wrapping_add(1);
                send(
                    &handle,
                    &ui,
                    &mut state,
                    SessionCommand::RequestClose,
                    Pending::RequestClose,
                );
            }
            slint::CloseRequestResponse::KeepWindowShown
        });
    }
    for confirm in [false, true] {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        let action = move || {
            if let Some(ui) = weak.upgrade() {
                let mut state = state.borrow_mut();
                state.local_problem = None;
                state.notice = None;
                let pending = if confirm {
                    Pending::Confirm
                } else {
                    Pending::Cancel
                };
                let command = if confirm {
                    SessionCommand::ConfirmInterrupt
                } else {
                    SessionCommand::CancelInterrupt
                };
                send(&handle, &ui, &mut state, command, pending);
            }
        };
        if confirm {
            ui.on_confirm_interrupt(action);
        } else {
            ui.on_cancel_interrupt(action);
        }
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let preferences = preferences_path.clone();
        ui.on_locale_selected(move |index| {
            if let Some(ui) = weak.upgrade() {
                let mut state = state.borrow_mut();
                state.locale = Locale::from_index(index);
                state.locale_chosen = true;
                state.render(&ui, true);
                remember(&ui, &state, preferences.as_deref());
            }
        });
    }
    for accent in [true, false] {
        let weak = ui.as_weak();
        let state = state.clone();
        let preferences = preferences_path.clone();
        let saved = move |_: i32| {
            if let Some(ui) = weak.upgrade() {
                remember(&ui, &state.borrow(), preferences.as_deref());
            }
        };
        if accent {
            ui.on_accent_selected(saved);
        } else {
            ui.on_appearance_selected(saved);
        }
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_endpoint_selected(move |index| {
            if let Some(ui) = weak.upgrade() {
                state.borrow().select_endpoint(&ui, index);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_show_address_code(move |index| {
            if let Some(ui) = weak.upgrade() {
                state.borrow().show_endpoint_code(&ui, index);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        ui.on_send_shared_text(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state.borrow_mut();
            if ui.get_busy() || ui.get_interaction_blocked() || !ui.get_running() {
                return;
            }
            let Some(revision) = state.shared_revision else {
                return;
            };
            let command = SessionCommand::PublishSharedText {
                text: ui.get_shared_draft().to_string(),
                expected_revision: revision,
            };
            send(&handle, &ui, &mut state, command, Pending::PublishText);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_refresh_shared_text(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state.borrow_mut();
            if let Some(text) = state.snapshot.as_ref().and_then(|s| s.shared_text.clone()) {
                ui.set_shared_draft(text.text.into());
                state.shared_revision = Some(text.revision);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_quick_folder(move |index| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state.borrow_mut();
            let Some((_, path)) = usize::try_from(index)
                .ok()
                .and_then(|index| state.common.get(index).cloned())
            else {
                return;
            };
            state.picker_ticket = state.picker_ticket.wrapping_add(1);
            ui.set_folder(path.to_string_lossy().into_owned().into());
            state.selected_files.clear();
            ui.set_file_selection("".into());
            state.native_folder = Some(path);
            state.local_problem = None;
            state.render(&ui, false);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        // X11 clipboard data requires its owner to live after the copy action.
        let clipboard = Rc::new(RefCell::new(None::<arboard::Clipboard>));
        ui.on_copy_address(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state.borrow_mut();
            let result = (|| {
                let mut clipboard = clipboard.borrow_mut();
                if clipboard.is_none() {
                    *clipboard = Some(arboard::Clipboard::new()?);
                }
                clipboard
                    .as_mut()
                    .expect("clipboard initialized")
                    .set_text(ui.get_selected_address().to_string())
            })();
            if result.is_err() {
                state.error(&ui, TextKey::ErrorCopy);
            } else {
                state.local_problem = None;
                state.notice = Some(TextKey::AddressCopied);
                state.render(&ui, false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_browser_result(move |opened| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state.borrow_mut();
            state.notice = None;
            if opened {
                state.local_problem = None;
                state.render(&ui, false);
            } else {
                state.error(&ui, TextKey::ErrorBrowser);
            }
        });
    }
    {
        let state = state.clone();
        let weak = ui.as_weak();
        ui.on_folder_edited(move || {
            let mut state = state.borrow_mut();
            state.invalidate_picker();
            state.selected_files.clear();
            if let Some(ui) = weak.upgrade() {
                ui.set_file_selection("".into());
            }
        });
    }
    let picker_updates = Arc::new(Latest::<PickerReply>::default());
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let replies = picker_updates.clone();
        ui.on_picker_ready(move || {
            let (Some(ui), Some(reply)) = (weak.upgrade(), replies.take()) else {
                return;
            };
            let mut state = state.borrow_mut();
            ui.set_picker_busy(false);
            if reply.ticket != state.picker_ticket
                || ui.get_running()
                || ui.get_confirming()
                || state
                    .snapshot
                    .as_ref()
                    .is_some_and(|snapshot| snapshot.exit_ready)
            {
                return;
            }
            if let Some(path) = reply.path {
                state.selected_files.clear();
                ui.set_file_selection("".into());
                ui.set_folder(path.to_string_lossy().into_owned().into());
                state.native_folder = Some(path);
                state.local_problem = None;
                state.render(&ui, false);
            }
            if let Some(files) = reply.files.filter(|files| !files.is_empty()) {
                ui.set_file_selection(
                    files
                        .iter()
                        .filter_map(|path| path.file_name())
                        .map(|name| name.to_string_lossy())
                        .collect::<Vec<_>>()
                        .join(", ")
                        .into(),
                );
                state.selected_files = files;
                ViewState::set_draft_permissions(&ui, share_host::SharingPermissions::default());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        let replies = picker_updates.clone();
        ui.on_choose_files(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if ui.get_running()
                || ui.get_busy()
                || ui.get_picker_busy()
                || ui.get_interaction_blocked()
            {
                return;
            }
            let mut state = state.borrow_mut();
            state.picker_ticket = state.picker_ticket.wrapping_add(1);
            let ticket = state.picker_ticket;
            let title = ui.get_files_label().to_string();
            let replies = replies.clone();
            let weak = ui.as_weak();
            ui.set_picker_busy(true);
            if handle
                .spawn_background(async move {
                    let files = rfd::AsyncFileDialog::new()
                        .set_title(&title)
                        .pick_files()
                        .await
                        .map(|files| {
                            files
                                .into_iter()
                                .map(|file| file.path().to_path_buf())
                                .collect()
                        });
                    if replies.push(PickerReply {
                        ticket,
                        path: None,
                        files,
                    }) && weak
                        .upgrade_in_event_loop(|ui| ui.invoke_picker_ready())
                        .is_err()
                    {
                        replies.discard();
                    }
                })
                .is_err()
            {
                ui.set_picker_busy(false);
                state.error(&ui, TextKey::ErrorPicker);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let handle = handle.clone();
        ui.on_choose_folder(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if ui.get_running()
                || ui.get_busy()
                || ui.get_picker_busy()
                || ui.get_interaction_blocked()
            {
                return;
            }
            let mut state = state.borrow_mut();
            state.picker_ticket = state.picker_ticket.wrapping_add(1);
            let ticket = state.picker_ticket;
            let title = text(state.locale, TextKey::ChooseFolder).to_owned();
            let replies = picker_updates.clone();
            let weak = ui.as_weak();
            ui.set_picker_busy(true);
            let result = handle.spawn_background(async move {
                let path = rfd::AsyncFileDialog::new()
                    .set_title(&title)
                    .pick_folder()
                    .await
                    .map(|folder| folder.path().to_path_buf());
                if replies.push(PickerReply {
                    ticket,
                    path,
                    files: None,
                }) && weak
                    .upgrade_in_event_loop(|ui| ui.invoke_picker_ready())
                    .is_err()
                {
                    replies.discard();
                }
            });
            if result.is_err() {
                ui.set_picker_busy(false);
                state.error(&ui, TextKey::ErrorPicker);
            }
        });
    }
    let weak = ui.as_weak();
    let preferences = preferences_path.clone();
    let background_state = state.clone();
    ui.on_background_mode_changed(move || {
        if let Some(ui) = weak.upgrade() {
            remember(&ui, &background_state.borrow(), preferences.as_deref());
        }
    });
    let weak = ui.as_weak();
    ui.on_background_request(move || {
        if let Some(ui) = weak.upgrade() {
            ui.window().set_minimized(true);
        }
    });
    let status = Rc::new(RefCell::new(
        None::<share_native_slint::desktop_status::DesktopStatus>,
    ));
    let status_timer = slint::Timer::default();
    let weak = ui.as_weak();
    let state_for_status = state.clone();
    let status_handle = handle.clone();
    let mut attempted = false;
    status_timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(200),
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if !attempted {
                attempted = true;
                let wake = ui.as_weak();
                *status.borrow_mut() = share_native_slint::desktop_status::DesktopStatus::new(
                    ui.get_product_name().as_str(),
                    move || {
                        let _ = wake.upgrade_in_event_loop(|ui| ui.window().set_minimized(false));
                    },
                )
                .ok();
                ui.set_status_available(status.borrow().is_some());
            }
            let mut status = status.borrow_mut();
            let Some(status) = status.as_mut() else {
                return;
            };
            let state = state_for_status.borrow();
            let address = state
                .snapshot
                .as_ref()
                .filter(|s| s.host.running)
                .and_then(|s| s.endpoints.first())
                .map(|e| e.url.as_str());
            status.update(address);
            drop(state);
            for action in status.poll() {
                ui.window().set_minimized(false);
                match action {
                    share_native_slint::desktop_status::Action::Open => {}
                    share_native_slint::desktop_status::Action::Stop => {
                        ui.set_settings_page(false);
                        ui.set_tools_page(false);
                        let mut state = state_for_status.borrow_mut();
                        if !state.pending.is_pending() {
                            send(
                                &status_handle,
                                &ui,
                                &mut state,
                                SessionCommand::RequestStop,
                                Pending::RequestStop,
                            );
                        }
                    }
                    share_native_slint::desktop_status::Action::Quit => {
                        let mut state = state_for_status.borrow_mut();
                        if !state.pending.is_pending() {
                            send(
                                &status_handle,
                                &ui,
                                &mut state,
                                SessionCommand::RequestClose,
                                Pending::RequestClose,
                            );
                        }
                    }
                }
            }
        },
    );
    let result = ui.run();
    // Ordinary close also saves drafts that have not been used to start a run.
    remember(&ui, &state.borrow(), preferences_path.as_deref());
    drop(bridge);
    result.map_err(Into::into)
}
