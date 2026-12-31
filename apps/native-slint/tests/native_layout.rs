#![cfg(feature = "gui")]
use i_slint_core::{
    accessibility::{
        nearest_accessible_item, AccessibilityAction, AccessibleStringProperty as Property,
    },
    item_tree::ItemRc,
    items::AccessibleRole,
    window::WindowInner,
};
use slint::{platform::WindowEvent, ComponentHandle, Model};
use std::time::Duration;
slint::include_modules!();
#[path = "../src/view.rs"]
#[allow(dead_code)]
mod view;
use share_host::{HostController, HostSession, SessionCommand};
use share_native_slint::bridge::BridgeUpdate;
use share_native_slint::presentation::Locale;
use view::{DiagnosticAction, Pending, ViewState};
fn control(ui: &AppWindow, role: AccessibleRole, label: &str) -> ItemRc {
    ItemRc::new_root(WindowInner::from_pub(ui.window()).component())
        .visit_descendants(|item| {
            if item.accessible_role() == role
                && item
                    .accessible_string_property(Property::Label)
                    .is_some_and(|s| s == label)
            {
                core::ops::ControlFlow::Break(item.clone())
            } else {
                core::ops::ControlFlow::Continue(())
            }
        })
        .unwrap_or_else(|| panic!("missing actual control: {label}"))
}
fn fixture() -> (AppWindow, ViewState) {
    slint::platform::set_platform(Box::new(i_slint_backend_testing::TestingBackend::new(
        i_slint_backend_testing::TestingBackendOptions {
            mock_time: true,
            ..Default::default()
        },
    )))
    .unwrap();
    let ui = AppWindow::new().unwrap();
    ui.set_ready(true);
    ui.set_opening_visible(false);
    ui.set_folder("PUBLIC-FOLDER".into());
    ui.set_product_name("inout".into());
    ui.window().set_size(slint::LogicalSize::new(780., 600.));
    ui.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    let mut state = ViewState::new(Locale::English, true, true, vec![], &ui);
    state.render(&ui, true);
    ui.show().unwrap();
    i_slint_backend_testing::mock_elapsed_time(Duration::ZERO);
    (ui, state)
}
#[test]
fn actual_start_action_stays_in_the_setup_workflow() {
    let (ui, _state) = fixture();
    let item = control(&ui, AccessibleRole::Button, "Start sharing");
    let rect = item.geometry();
    let p = item.map_to_native_window(rect.center());
    assert!((280. ..550.).contains(&p.y), "setup Start center: {}", p.y);
    assert_eq!(rect.size.height, 48.);
    ui.hide().unwrap();
}

fn settle() {
    i_slint_backend_testing::mock_elapsed_time(Duration::ZERO);
}
fn activate(ui: &AppWindow, label: &str) {
    control(ui, AccessibleRole::Button, label).accessible_action(&AccessibilityAction::Default);
    settle();
}
fn focused(ui: &AppWindow) -> String {
    WindowInner::from_pub(ui.window())
        .focus_item
        .borrow()
        .upgrade()
        .map(nearest_accessible_item)
        .and_then(|i| i.accessible_string_property(Property::Label))
        .map(|s| s.to_string())
        .unwrap_or_default()
}
fn snapshot() -> share_host::SessionSnapshot {
    HostSession::new(HostController::new("unopened".into())).snapshot()
}
fn running() -> share_host::SessionSnapshot {
    let mut s = snapshot();
    s.host.running = true;
    s.host.root = Some("PUBLIC-FOLDER".into());
    s.policy = Some(share_http::PolicyStatus {
        revision: 1,
        permissions: share_host::SharingPermissions::default().into(),
        auth_required: false,
    });
    s.endpoints = vec![share_host::ShareEndpoint {
        url: "http://192.0.2.4:8123".into(),
        interface: "public-wifi".into(),
        kind: share_host::LinkKind::Wifi,
    }];
    s
}

#[test]
fn settings_navigation_keeps_setup_drafts_and_blocks_hidden_start() {
    let (ui, _state) = fixture();
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let observed = calls.clone();
    ui.on_start_sharing(move || observed.set(observed.get() + 1));
    activate(&ui, "Settings");
    assert!(ui.get_settings_page());
    control(&ui, AccessibleRole::Button, "Start sharing")
        .accessible_action(&AccessibilityAction::Default);
    assert_eq!(
        calls.get(),
        0,
        "hidden Home action is unavailable on Settings"
    );
    assert_eq!(ui.get_folder(), "PUBLIC-FOLDER");
    activate(&ui, "Sharing");
    assert!(!ui.get_settings_page());
    activate(&ui, "Start sharing");
    assert_eq!(calls.get(), 1);
    ui.hide().unwrap();
}

#[test]
fn secondary_address_qr_preserves_primary_and_uses_actual_tools_port() {
    let (ui, mut state) = fixture();
    let mut snapshot = running();
    snapshot.endpoints = vec![
        share_host::ShareEndpoint {
            url: "http://192.168.1.2:7103".into(),
            interface: "wifi".into(),
            kind: share_host::LinkKind::Wifi,
        },
        share_host::ShareEndpoint {
            url: "http://10.0.0.2:7103".into(),
            interface: "ethernet".into(),
            kind: share_host::LinkKind::Wired,
        },
    ];
    snapshot.host.active_settings = Some(share_host::ActiveSettings {
        network: true,
        port: 7103,
        uploads: false,
        manage: false,
        auth_required: false,
        tools: true,
        tools_port: Some(7204),
    });
    state.snapshot = Some(snapshot);
    ui.set_running(true);
    state.render(&ui, true);
    let primary = ui.get_selected_address();
    assert_eq!(
        ui.get_tools_address(),
        "http://192.168.1.2:7204/?view=tools"
    );
    state.show_endpoint_code(&ui, 1);
    assert!(ui.get_qr_visible());
    assert_eq!(ui.get_qr_address(), "http://10.0.0.2:7103");
    assert_eq!(ui.get_selected_address(), primary);
    assert!(ui.get_qr_side() > 0);
    ui.invoke_hide_qr();
    assert!(!ui.get_qr_visible());
    assert_eq!(ui.get_restore_code_index(), 1);
    ui.hide().unwrap();
}
fn update(
    state: &mut ViewState,
    ui: &AppWindow,
    snapshot: share_host::SessionSnapshot,
    completed_command: u64,
) {
    state.apply(
        ui,
        BridgeUpdate {
            snapshot,
            completed_command,
        },
    );
    settle();
}

#[test]
fn actual_connection_actions_and_header_fit_all_locales_and_eight_role_sets() {
    let (ui, mut state) = fixture();
    for size in [(780., 600.), (1000., 780.)] {
        ui.window()
            .set_size(slint::LogicalSize::new(size.0, size.1));
        for locale in [Locale::English, Locale::Simplified, Locale::Traditional] {
            state.locale = locale;
            state.render(&ui, true);
            for appearance in [1, 2] {
                for accent in 0..4 {
                    ui.global::<Theme>().set_appearance(appearance);
                    ui.global::<Theme>().set_accent_index(accent);
                    state.pending.begin(1, Pending::Start);
                    update(&mut state, &ui, running(), 1);
                    let l = ui.global::<Tr>().get_l();
                    for label in [&l.language, &l.theme, &l.appearance] {
                        let i = control(&ui, AccessibleRole::Combobox, label);
                        assert_eq!(i.geometry().size.height, 40.);
                    }
                    assert_eq!(
                        control(&ui, AccessibleRole::Button, &l.about)
                            .geometry()
                            .size
                            .height,
                        40.
                    );
                    for (role, label) in [
                        (AccessibleRole::TextInput, &l.address),
                        (AccessibleRole::Button, &l.copy_address),
                        (AccessibleRole::Button, &l.open_browser),
                    ] {
                        for _ in 0..80 {
                            if focused(&ui) == label.as_str() {
                                break;
                            }
                            ui.window().dispatch_event(WindowEvent::KeyPressed {
                                text: slint::platform::Key::Tab.into(),
                            });
                            ui.window().dispatch_event(WindowEvent::KeyReleased {
                                text: slint::platform::Key::Tab.into(),
                            });
                            settle();
                        }
                        let i = control(&ui, role, label);
                        let rect = i.geometry();
                        let p = i.map_to_native_window(rect.center());
                        assert!(
                            p.x > 380.
                                && p.x < size.0 - 24.
                                && p.y > 64.
                                && p.y + rect.size.height / 2. <= size.1 - 8.,
                            "{label} {size:?}: {p:?} {rect:?}"
                        );
                    }
                    let stop = control(&ui, AccessibleRole::Button, &l.stop);
                    assert_eq!(stop.geometry().size.height, 48.);
                    assert!(stop.geometry().size.width >= 180.);
                    let p = stop.map_to_native_window(stop.geometry().center());
                    assert!((200. ..550.).contains(&p.y));
                    ui.invoke_focus_stop();
                    settle();
                    assert_eq!(focused(&ui), l.stop.as_str());
                }
            }
        }
    }
    ui.hide().unwrap();
}

#[test]
fn actual_brand_keyboard_and_pointer_activate_only_five_and_stopped_panel_is_guarded() {
    let (ui, mut state) = fixture();
    update(&mut state, &ui, snapshot(), 0);
    let shared = std::rc::Rc::new(std::cell::RefCell::new(state));
    let observed = shared.clone();
    let weak = ui.as_weak();
    ui.on_brand_activated(move || {
        let ui = weak.upgrade().unwrap();
        observed
            .borrow_mut()
            .activate_brand(&ui, std::time::Instant::now());
    });
    ui.invoke_focus_brand();
    for _ in 0..4 {
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::platform::Key::Return.into(),
        });
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: slint::platform::Key::Return.into(),
        });
        settle();
        assert!(!ui.get_diagnostics_visible());
    }
    let item = control(&ui, AccessibleRole::Button, "inout");
    let p = item.map_to_native_window(item.geometry().center());
    let position = slint::LogicalPosition::new(p.x, p.y);
    let button = slint::platform::PointerEventButton::Left;
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    ui.window()
        .dispatch_event(WindowEvent::PointerPressed { position, button });
    ui.window()
        .dispatch_event(WindowEvent::PointerReleased { position, button });
    settle();
    assert!(ui.get_diagnostics_visible());
    assert_eq!(focused(&ui), "Diagnostics");
    for label in ["Download buffer", "Connections"] {
        assert_eq!(
            control(&ui, AccessibleRole::Combobox, label)
                .accessible_string_property(Property::Enabled)
                .unwrap(),
            "false"
        );
    }
    assert!(shared
        .borrow()
        .diagnostic_command(&ui, DiagnosticAction::Run)
        .is_none());
    assert!(matches!(
        shared
            .borrow()
            .diagnostic_command(&ui, DiagnosticAction::Close),
        Some(SessionCommand::SetDiagnosticMode(false))
    ));
    ui.hide().unwrap();
}

#[test]
fn diagnostic_actual_values_commands_watermarks_drafts_and_close_are_owned() {
    let (ui, mut state) = fixture();
    let mut s = running();
    update(&mut state, &ui, s.clone(), 0);
    ui.set_diagnostics_visible(true);
    s.diagnostics.status.enabled = true;
    update(&mut state, &ui, s.clone(), 0);
    control(&ui, AccessibleRole::Combobox, "Download buffer")
        .accessible_action(&AccessibilityAction::SetValue("128 KiB".into()));
    control(&ui, AccessibleRole::Combobox, "Connections")
        .accessible_action(&AccessibilityAction::SetValue("8".into()));
    control(
        &ui,
        AccessibleRole::TextInput,
        "File path in the shared folder",
    )
    .accessible_action(&AccessibilityAction::SetValue("folder/file.txt".into()));
    settle();
    assert!(matches!(
        state.diagnostic_command(&ui, DiagnosticAction::Apply),
        Some(SessionCommand::SetDownloadBuffer(128))
    ));
    assert!(
        matches!(state.diagnostic_command(&ui,DiagnosticAction::Run),Some(SessionCommand::RunDiagnosticTest{path,connections:8}) if path=="folder/file.txt")
    );
    control(&ui, AccessibleRole::Combobox, "Download buffer")
        .accessible_action(&AccessibilityAction::SetValue("129 KiB".into()));
    assert_eq!(ui.get_diagnostic_buffer_index(), 7);
    state.diagnostic_pending.begin(2, DiagnosticAction::Apply);
    update(&mut state, &ui, s.clone(), 1);
    assert!(ui.get_diagnostic_pending());
    assert!(!ui.get_busy());
    assert_eq!(ui.get_diagnostic_buffer_index(), 7);
    s.diagnostics.status.buffer_kib = 128;
    update(&mut state, &ui, s.clone(), 2);
    assert!(!ui.get_diagnostic_pending());
    s.diagnostics.status.running = true;
    update(&mut state, &ui, s.clone(), 2);
    assert!(state
        .diagnostic_command(&ui, DiagnosticAction::Run)
        .is_none());
    assert!(state
        .diagnostic_command(&ui, DiagnosticAction::Apply)
        .is_none());
    assert!(matches!(
        state.diagnostic_command(&ui, DiagnosticAction::Cancel),
        Some(SessionCommand::CancelDiagnosticTest)
    ));
    assert_eq!(
        control(&ui, AccessibleRole::Button, "Stop sharing")
            .accessible_string_property(Property::Enabled)
            .unwrap(),
        "true"
    );
    activate(&ui, "Permissions");
    control(&ui, AccessibleRole::Switch, "Rename").accessible_action(&AccessibilityAction::Default);
    settle();
    assert!(state.permissions_command(&ui).is_some());
    for locale in [Locale::Simplified, Locale::Traditional, Locale::English] {
        state.locale = locale;
        state.render(&ui, true);
        assert_eq!(ui.get_diagnostic_path(), "folder/file.txt");
        assert_eq!(ui.get_diagnostic_buffer_index(), 7);
        assert!(ui.get_draft_rename());
    }
    state.diagnostic_pending.begin(3, DiagnosticAction::Close);
    s.diagnostics.problem = Some("private /host/path secret".into());
    update(&mut state, &ui, s.clone(), 3);
    assert!(ui.get_diagnostics_visible());
    assert!(ui.get_diagnostic_status().contains("close"));
    assert!(!ui.get_diagnostic_status().contains("/host"));
    state.diagnostic_pending.begin(4, DiagnosticAction::Close);
    s.diagnostics.problem = None;
    s.diagnostics.status = Default::default();
    update(&mut state, &ui, s, 4);
    assert!(!ui.get_diagnostics_visible());
    assert_eq!(focused(&ui), "inout");
    assert!(ui.get_diagnostic_path().is_empty());
    ui.hide().unwrap();
}

#[test]
fn panel_heading_and_keyboard_controls_scroll_in_the_document() {
    let (ui, mut state) = fixture();
    let mut s = running();
    s.diagnostics.status.enabled = true;
    update(&mut state, &ui, s, 0);
    ui.set_diagnostics_visible(true);
    ui.invoke_focus_diagnostics();
    settle();
    assert_eq!(focused(&ui), "Diagnostics");

    for target in [
        "Close diagnostics",
        "Download buffer",
        "Connections",
        "File path in the shared folder",
    ] {
        for _ in 0..40 {
            if focused(&ui) == target {
                break;
            }
            ui.window().dispatch_event(WindowEvent::KeyPressed {
                text: slint::platform::Key::Tab.into(),
            });
            ui.window().dispatch_event(WindowEvent::KeyReleased {
                text: slint::platform::Key::Tab.into(),
            });
            settle();
        }
        assert_eq!(focused(&ui), target);
        let role = if target == "Close diagnostics" {
            AccessibleRole::Button
        } else if target == "File path in the shared folder" {
            AccessibleRole::TextInput
        } else {
            AccessibleRole::Combobox
        };
        let item = control(&ui, role, target);
        let p = item.map_to_native_window(item.geometry().center());
        assert!(
            (64. ..590.).contains(&p.y),
            "focused {target} obscured at {p:?}"
        );
    }
    ui.window().dispatch_event(WindowEvent::KeyPressed {
        text: slint::platform::Key::Backtab.into(),
    });
    ui.window().dispatch_event(WindowEvent::KeyReleased {
        text: slint::platform::Key::Backtab.into(),
    });
    settle();
    assert_eq!(focused(&ui), "Connections");
    ui.window().dispatch_event(WindowEvent::KeyPressed {
        text: slint::platform::Key::Tab.into(),
    });
    ui.window().dispatch_event(WindowEvent::KeyReleased {
        text: slint::platform::Key::Tab.into(),
    });
    settle();
    assert_eq!(focused(&ui), "File path in the shared folder");
    let item = control(
        &ui,
        AccessibleRole::TextInput,
        "File path in the shared folder",
    );
    item.accessible_action(&AccessibilityAction::SetValue("file.bin".into()));
    settle();
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let observed = calls.clone();
    ui.on_diagnostic_run(move || observed.set(observed.get() + 1));
    for _ in 0..20 {
        if focused(&ui) == "Run read-only test" {
            break;
        }
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::platform::Key::Tab.into(),
        });
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: slint::platform::Key::Tab.into(),
        });
        settle();
    }
    let item = control(&ui, AccessibleRole::Button, "Run read-only test");
    let p = item.map_to_native_window(item.geometry().center());
    assert!((64. ..590.).contains(&p.y));
    let position = slint::LogicalPosition::new(p.x, p.y);
    let button = slint::platform::PointerEventButton::Left;
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    ui.window()
        .dispatch_event(WindowEvent::PointerPressed { position, button });
    ui.window()
        .dispatch_event(WindowEvent::PointerReleased { position, button });
    settle();
    assert_eq!(calls.get(), 1);
    ui.hide().unwrap();
}

#[test]
fn reports_and_errors_use_actual_values_and_passive_updates_do_not_reopen_or_steal_focus() {
    let (ui, mut state) = fixture();
    let mut s = running();
    s.diagnostics.status.enabled = true;
    ui.set_diagnostics_visible(true);
    update(&mut state, &ui, s.clone(), 0);
    ui.set_diagnostic_path("file.bin".into());
    ui.set_diagnostic_buffer_index(5);
    ui.invoke_focus_diagnostic_run();
    settle();
    let focus = focused(&ui);
    s.diagnostics.status.result = Some(share_host::DiagnosticReport {
        bytes: 10003,
        duration_ms: 12.5,
        mib_per_second: 0.76,
        buffer_kib: 64,
        connections: 4,
    });
    update(&mut state, &ui, s.clone(), 0);
    assert_eq!(ui.get_diagnostic_bytes(), "10003");
    assert_eq!(ui.get_diagnostic_duration(), "12.5 ms");
    assert_eq!(ui.get_diagnostic_throughput(), "0.76 MiB/s");
    assert_eq!(
        ui.get_diagnostic_sample(),
        "64 KiB buffer with 4 connections"
    );
    assert_eq!(focused(&ui), focus);
    assert_eq!(ui.get_diagnostic_buffer_index(), 5);
    for locale in [Locale::Simplified, Locale::Traditional, Locale::English] {
        state.locale = locale;
        state.render(&ui, true);
        assert_eq!(
            focused(&ui),
            share_native_slint::presentation::text(
                locale,
                share_native_slint::presentation::TextKey::DiagnosticRun
            )
        );
        assert_eq!(ui.get_diagnostic_path(), "file.bin");
    }
    s.diagnostics.status.result.as_mut().unwrap().mib_per_second = f64::NAN;
    update(&mut state, &ui, s.clone(), 0);
    assert!(ui.get_diagnostic_bytes().is_empty());
    s.diagnostics.problem = Some("unknown secret host /private/path".into());
    update(&mut state, &ui, s.clone(), 0);
    assert!(ui.get_diagnostic_status().starts_with("Could not complete"));
    assert!(!ui.get_diagnostic_status().contains("secret"));
    state.diagnostic_local_problem =
        Some(share_native_slint::presentation::TextKey::DiagnosticCloseError);
    update(&mut state, &ui, s.clone(), 0);
    assert!(ui.get_diagnostic_status().contains("close diagnostics"));
    s.diagnostics.problem = None;
    s.diagnostics.status = Default::default();
    state.diagnostic_pending.begin(9, DiagnosticAction::Close);
    update(&mut state, &ui, s.clone(), 8);
    assert!(ui.get_diagnostics_visible());
    update(&mut state, &ui, s.clone(), 9);
    assert!(!ui.get_diagnostics_visible());
    assert_eq!(focused(&ui), "inout");
    s.diagnostics.status.enabled = true;
    s.diagnostics.status.running = true;
    update(&mut state, &ui, s, 9);
    assert!(!ui.get_diagnostics_visible());
    assert_eq!(focused(&ui), "inout");
    ui.hide().unwrap();
}

#[test]
fn accepted_start_motion_is_single_and_reduced_motion_never_delays_authority() {
    let (ui, mut state) = fixture();
    ui.global::<Theme>().set_reduce_motion(true);
    state.pending.begin(1, Pending::Start);
    update(&mut state, &ui, running(), 1);
    assert_eq!(ui.get_connection_arrival(), 1.);
    assert_eq!(focused(&ui), "Stop sharing");
    assert!(!ui.get_busy());
    ui.global::<Theme>().set_reduce_motion(false);
    update(&mut state, &ui, snapshot(), 1);
    state.pending.begin(2, Pending::Start);
    update(&mut state, &ui, running(), 2);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(3));
    settle();
    assert_eq!(ui.get_connection_arrival(), 1.);
    ui.invoke_focus_brand();
    let focus = focused(&ui);
    state.locale = Locale::Traditional;
    state.render(&ui, true);
    update(&mut state, &ui, running(), 2);
    assert_eq!(ui.get_connection_arrival(), 1.);
    assert_eq!(focused(&ui), focus);
    ui.global::<Theme>().set_reduce_motion(true);
    settle();
    assert_eq!(ui.get_connection_arrival(), 1.);
    ui.hide().unwrap();
}

#[test]
fn long_fallback_name_wraps_header_and_keeps_settings_usable() {
    let (ui, mut state) = fixture();
    let name = "共享资料夹 — An intentionally long application name";
    ui.set_product_name(name.into());
    state.render(&ui, true);
    settle();
    let brand = control(&ui, AccessibleRole::Button, name);
    assert_eq!(
        brand.accessible_string_property(Property::Label).unwrap(),
        name
    );
    let settings = control(&ui, AccessibleRole::Button, "Settings");
    let p = settings.map_to_native_window(settings.geometry().center());
    assert!(p.y > 60. && p.y < 180.);
    activate(&ui, "Settings");
    settle();
    let language = control(&ui, AccessibleRole::Combobox, "Language");
    assert!(
        language
            .map_to_native_window(language.geometry().center())
            .y
            > p.y
    );
    assert_eq!(language.geometry().size.height, 40.);
    activate(&ui, "Sharing");
    settle();
    let start = control(&ui, AccessibleRole::Button, "Start sharing");
    let p = start.map_to_native_window(start.geometry().center());
    let preset = control(&ui, AccessibleRole::RadioButton, "Allow file management");
    assert!(p.y > preset.map_to_native_window(preset.geometry().center()).y);
    ui.hide().unwrap();
}

fn luminance(color: slint::Color) -> f64 {
    let channel = |v: u8| {
        let f = f64::from(v) / 255.;
        if f <= 0.04045 {
            f / 12.92
        } else {
            ((f + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.red()) + 0.7152 * channel(color.green()) + 0.0722 * channel(color.blue())
}
fn contrast(a: slint::Color, b: slint::Color) -> f64 {
    let a = luminance(a);
    let b = luminance(b);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
#[test]
fn actual_theme_roles_support_the_new_header_connection_permission_and_diagnostic_pairs() {
    let (ui, _state) = fixture();
    for appearance in [1, 2] {
        for accent in 0..4 {
            let theme = ui.global::<Theme>();
            theme.set_appearance(appearance);
            theme.set_accent_index(accent);
            settle();
            for (label, fg, bg) in [
                ("paper copy", theme.get_ink(), theme.get_paper()),
                ("hints", theme.get_muted(), theme.get_paper()),
                ("surface controls", theme.get_ink(), theme.get_surface()),
                (
                    "surface placeholders",
                    theme.get_muted(),
                    theme.get_surface(),
                ),
                ("stopped connection", theme.get_ink(), theme.get_sunken()),
                ("stopped hints", theme.get_muted(), theme.get_sunken()),
                (
                    "running connection",
                    theme.get_shell_ink(),
                    theme.get_shell(),
                ),
                ("running hints", theme.get_shell_muted(), theme.get_shell()),
                ("selected controls", theme.get_ink(), theme.get_wash()),
                ("errors", theme.get_error(), theme.get_error_bg()),
                ("primary action", theme.get_on_accent(), theme.get_accent()),
            ] {
                assert!(
                    contrast(fg, bg) >= 4.5,
                    "{appearance}/{accent}/{label}: {}",
                    contrast(fg, bg)
                );
            }
            for bg in [theme.get_paper(), theme.get_surface(), theme.get_wash()] {
                assert!(contrast(theme.get_accent(), bg) >= 3.);
            }
            assert!(contrast(theme.get_code_ink(), theme.get_code_plate()) >= 7.);
        }
    }
    ui.hide().unwrap();
}

#[test]
fn diagnostic_focus_targets_stay_enabled_and_confirmation_owns_coalesced_close() {
    let (ui, mut state) = fixture();
    let mut s = running();
    s.diagnostics.status.enabled = true;
    ui.set_diagnostics_visible(true);
    update(&mut state, &ui, s.clone(), 0);
    ui.invoke_show_about();
    settle();
    assert!(state
        .diagnostic_command(&ui, DiagnosticAction::Close)
        .is_none());
    assert!(!state.activate_brand(&ui, std::time::Instant::now()));
    ui.invoke_hide_about();
    settle();
    for action in [DiagnosticAction::Apply, DiagnosticAction::Restore] {
        state.diagnostic_pending.begin(1, action);
        update(&mut state, &ui, s.clone(), 1);
        assert_eq!(focused(&ui), "Close diagnostics");
    }
    ui.set_diagnostic_path("file.bin".into());
    s.diagnostics.status.running = true;
    s.diagnostics.problem = Some("cancel failed".into());
    state.diagnostic_pending.begin(2, DiagnosticAction::Cancel);
    update(&mut state, &ui, s.clone(), 2);
    assert_eq!(focused(&ui), "Close diagnostics");
    assert!(ui.get_diagnostic_status().contains("cancel"));
    s.diagnostics.status = Default::default();
    s.diagnostics.problem = None;
    s.confirmation = Some(share_host::Interrupt::Close);
    state.diagnostic_pending.begin(3, DiagnosticAction::Close);
    update(&mut state, &ui, s.clone(), 3);
    assert!(ui.get_confirming());
    assert_eq!(focused(&ui), "Keep sharing");
    assert!(!ui.get_diagnostics_visible());
    ui.hide().unwrap();
}

#[test]
fn real_transfer_binding_names_confirmed_publication_saved_and_delivery_sent() {
    let (ui, mut state) = fixture();
    let mut s = running();
    for (locale, saved, sent) in [
        (Locale::English, "Saved", "Sent"),
        (Locale::Simplified, "已保存", "已发送"),
        (Locale::Traditional, "已儲存", "已傳送"),
    ] {
        state.locale = locale;
        state.render(&ui, true);
        let published = share_http::TransferRecord {
            id: 1,
            kind: share_http::TransferKind::Upload,
            path: "公共文件名.bin".into(),
            state: share_http::TransferState::Published,
            bytes: 10003,
            total: Some(10003),
            policy_revision: 1,
            started_ms: 0,
            finished_ms: Some(1),
        };
        let mut served = published.clone();
        served.id = 2;
        served.kind = share_http::TransferKind::Download;
        served.state = share_http::TransferState::Served;
        s.transfers.records = vec![published, served];
        update(&mut state, &ui, s.clone(), 0);
        let rows: Vec<_> = slint::Model::iter(&ui.get_transfers()).collect();
        assert!(rows.iter().any(|r| r.state == saved));
        assert!(rows.iter().any(|r| r.state == sent));
    }
    ui.hide().unwrap();
}

#[test]
fn real_common_folder_controls_and_readable_presets_remain_reachable() {
    let (ui, mut state) = fixture();
    state.common = vec![
        (
            share_native_slint::folders::CommonFolder::Home,
            "public-home".into(),
        ),
        (
            share_native_slint::folders::CommonFolder::Desktop,
            "public-desktop".into(),
        ),
        (
            share_native_slint::folders::CommonFolder::Documents,
            "public-documents".into(),
        ),
        (
            share_native_slint::folders::CommonFolder::Downloads,
            "public-downloads".into(),
        ),
    ];
    for locale in [Locale::English, Locale::Simplified, Locale::Traditional] {
        state.locale = locale;
        state.render(&ui, true);
        settle();
        let l = ui.global::<Tr>().get_l();
        if control(&ui, AccessibleRole::Button, &l.common_folders)
            .accessible_string_property(Property::Expanded)
            .is_some_and(|value| value == "false")
        {
            activate(&ui, &l.common_folders);
        }
        for label in [&l.home, &l.desktop, &l.documents, &l.downloads] {
            let i = control(&ui, AccessibleRole::Button, label);
            let p = i.map_to_native_window(i.geometry().center());
            assert!(
                p.x - i.geometry().size.width / 2. >= 40.
                    && p.x + i.geometry().size.width / 2. <= 348.,
                "{label}: {p:?} {:?}",
                i.geometry()
            );
        }
        for label in [&l.readonly, &l.uploadable, &l.manageable] {
            for _ in 0..80 {
                if focused(&ui) == label.as_str() {
                    break;
                }
                ui.window().dispatch_event(WindowEvent::KeyPressed {
                    text: slint::platform::Key::Tab.into(),
                });
                ui.window().dispatch_event(WindowEvent::KeyReleased {
                    text: slint::platform::Key::Tab.into(),
                });
                settle();
            }
            let i = control(&ui, AccessibleRole::RadioButton, label);
            let p = i.map_to_native_window(i.geometry().center());
            assert_eq!(focused(&ui), label.as_str());
            assert!(
                p.y >= 64. && p.y < 600.,
                "focused preset outside document: {label}: {p:?}"
            );
            assert!(i.geometry().size.height >= 36.);
            // Expanded locations may scroll; keyboard traversal exposes the
            // complete preset row without changing its full accessible detail.
            if p.y + i.geometry().size.height / 2. > 592. {
                ui.window().dispatch_event(WindowEvent::PointerScrolled {
                    position: slint::LogicalPosition::new(240., 400.),
                    delta_x: 0.,
                    delta_y: -120.,
                });
                settle();
                let p = i.map_to_native_window(i.geometry().center());
                assert!(p.y + i.geometry().size.height / 2. <= 592.);
            }
        }
    }
    ui.hide().unwrap();
}

fn actual_text(ui: &AppWindow, expected: &str) -> ItemRc {
    for _ in 0..12 {
        let found = ItemRc::new_root(WindowInner::from_pub(ui.window()).component())
            .visit_descendants(|item| {
                let matches = item
                    .downcast::<i_slint_core::items::SimpleText>()
                    .is_some_and(|text| text.as_pin_ref().text() == expected)
                    || item
                        .downcast::<i_slint_core::items::ComplexText>()
                        .is_some_and(|text| text.as_pin_ref().text() == expected);
                if matches && item.is_visible() {
                    core::ops::ControlFlow::Break(item.clone())
                } else {
                    core::ops::ControlFlow::Continue(())
                }
            });
        if let Some(found) = found {
            return found;
        }
        ui.window().dispatch_event(WindowEvent::PointerScrolled {
            position: slint::LogicalPosition::new(500., 400.),
            delta_x: 0.,
            delta_y: -100.,
        });
        settle();
    }

    ItemRc::new_root(WindowInner::from_pub(ui.window()).component())
        .visit_descendants(|item| {
            let matches = item
                .downcast::<i_slint_core::items::SimpleText>()
                .is_some_and(|text| text.as_pin_ref().text() == expected)
                || item
                    .downcast::<i_slint_core::items::ComplexText>()
                    .is_some_and(|text| text.as_pin_ref().text() == expected);
            if matches && item.is_visible() {
                core::ops::ControlFlow::Break(item.clone())
            } else {
                core::ops::ControlFlow::Continue(())
            }
        })
        .unwrap_or_else(|| panic!("visible actual text missing: {expected}"))
}
fn reveal_panel(ui: &AppWindow) {
    ui.invoke_focus_diagnostic_close();
    settle();
}

#[test]
fn review_completion_keeps_about_focus_for_success_and_failure() {
    let (ui, mut state) = fixture();
    for action in [
        DiagnosticAction::Apply,
        DiagnosticAction::Restore,
        DiagnosticAction::Cancel,
        DiagnosticAction::Close,
    ] {
        for failure in [false, true] {
            let mut s = running();
            s.diagnostics.status.enabled = true;
            ui.set_diagnostics_visible(true);
            update(&mut state, &ui, s.clone(), 0);
            state.diagnostic_pending.begin(10, action);
            ui.set_diagnostic_pending(true);
            ui.invoke_show_about();
            settle();
            assert_eq!(focused(&ui), "Close");
            if failure {
                s.diagnostics.problem = Some("safe failure".into());
            } else if action == DiagnosticAction::Close {
                s.diagnostics.status = Default::default();
            }
            update(&mut state, &ui, s, 10);
            assert_eq!(
                focused(&ui),
                "Close",
                "completion behind About: failed={failure}"
            );
            assert!(ui.get_interaction_blocked());
            ui.invoke_hide_about();
            settle();
        }
    }
    ui.hide().unwrap();
}

#[test]
fn review_stopped_close_and_active_cleanup_errors_stay_visible() {
    let (ui, mut state) = fixture();
    for locale in [Locale::English, Locale::Simplified, Locale::Traditional] {
        state.locale = locale;
        state.render(&ui, true);
        let mut s = snapshot();
        ui.set_diagnostics_visible(true);
        update(&mut state, &ui, s.clone(), 0);
        state.diagnostic_pending.begin(11, DiagnosticAction::Close);
        s.diagnostics.problem = Some("safe failure".into());
        update(&mut state, &ui, s, 11);
        reveal_panel(&ui);
        let close_error = share_native_slint::presentation::text(
            locale,
            share_native_slint::presentation::TextKey::DiagnosticCloseError,
        );
        assert_eq!(ui.get_diagnostic_status(), close_error);
        actual_text(&ui, close_error);
        for (action, key) in [
            (
                DiagnosticAction::Cancel,
                share_native_slint::presentation::TextKey::DiagnosticCancelError,
            ),
            (
                DiagnosticAction::Close,
                share_native_slint::presentation::TextKey::DiagnosticCloseError,
            ),
        ] {
            let mut s = running();
            s.diagnostics.status.enabled = true;
            s.diagnostics.status.running = true;
            update(&mut state, &ui, s.clone(), 11);
            state.diagnostic_pending.begin(12, action);
            s.diagnostics.problem = Some("safe failure".into());
            update(&mut state, &ui, s, 12);
            reveal_panel(&ui);
            let error = share_native_slint::presentation::text(locale, key);
            assert_eq!(ui.get_diagnostic_status(), error);
            // Scroll to the actual status, using real document input rather than changing UI coordinates.
            for _ in 0..5 {
                ui.window().dispatch_event(WindowEvent::PointerScrolled {
                    position: slint::LogicalPosition::new(500., 400.),
                    delta_x: 0.,
                    delta_y: -120.,
                });
                settle();
            }
            actual_text(&ui, error);
        }
    }
    ui.hide().unwrap();
}

#[test]
fn review_current_buffer_is_distinct_from_draft_and_prior_sample() {
    let (ui, mut state) = fixture();
    let mut s = running();
    s.diagnostics.status.enabled = true;
    s.diagnostics.status.buffer_kib = 128;
    ui.set_diagnostics_visible(true);
    update(&mut state, &ui, s.clone(), 0);
    control(&ui, AccessibleRole::Combobox, "Download buffer")
        .accessible_action(&AccessibilityAction::SetValue("16 KiB".into()));
    settle();
    reveal_panel(&ui);
    actual_text(&ui, "Current buffer: 128 KiB");
    assert_eq!(ui.get_diagnostic_buffer_index(), 0);
    state.diagnostic_pending.begin(13, DiagnosticAction::Apply);
    s.diagnostics.problem = Some("safe failure".into());
    update(&mut state, &ui, s.clone(), 13);
    reveal_panel(&ui);
    actual_text(&ui, "Current buffer: 128 KiB");
    assert_eq!(ui.get_diagnostic_buffer_index(), 0);
    s.diagnostics.problem = None;
    s.diagnostics.status.result = Some(share_host::DiagnosticReport {
        bytes: 10003,
        duration_ms: 1.,
        mib_per_second: 1.,
        buffer_kib: 64,
        connections: 4,
    });
    update(&mut state, &ui, s.clone(), 13);
    assert_eq!(
        ui.get_diagnostic_sample(),
        "64 KiB buffer with 4 connections"
    );
    actual_text(&ui, "Current buffer: 128 KiB");
    state.diagnostic_pending.begin(14, DiagnosticAction::Apply);
    s.diagnostics.status.buffer_kib = 16;
    update(&mut state, &ui, s.clone(), 14);
    reveal_panel(&ui);
    actual_text(&ui, "Current buffer: 16 KiB");
    assert_eq!(
        ui.get_diagnostic_sample(),
        "64 KiB buffer with 4 connections"
    );
    for (locale, label) in [
        (Locale::Simplified, "当前缓冲区：16 KiB"),
        (Locale::Traditional, "目前緩衝區：16 KiB"),
    ] {
        state.locale = locale;
        state.render(&ui, true);
        settle();
        actual_text(&ui, label);
        assert_eq!(ui.get_diagnostic_buffer_index(), 0);
    }
    ui.hide().unwrap();
}

#[test]
fn review_shell_controls_use_visible_focus_rings_in_all_themes() {
    let (ui, mut state) = fixture();
    update(&mut state, &ui, running(), 0);
    for appearance in [1, 2] {
        for accent in 0..4 {
            ui.global::<Theme>().set_appearance(appearance);
            ui.global::<Theme>().set_accent_index(accent);
            settle();
            ui.invoke_focus_stop();
            for target in ["Share address", "Copy address", "Open in browser"] {
                let role = if target == "Share address" {
                    AccessibleRole::TextInput
                } else {
                    AccessibleRole::Button
                };
                let candidate = control(&ui, role, target);
                for _ in 0..20 {
                    let center = candidate.map_to_native_window(candidate.geometry().center());
                    if (170. ..560.).contains(&center.y) {
                        break;
                    }
                    ui.window().dispatch_event(WindowEvent::PointerScrolled {
                        position: slint::LogicalPosition::new(500., 400.),
                        delta_x: 0.,
                        delta_y: if center.y < 170. { 120. } else { -120. },
                    });
                    settle();
                }
                let center = candidate.map_to_native_window(candidate.geometry().center());
                let position = slint::LogicalPosition::new(center.x, center.y);
                let button = slint::platform::PointerEventButton::Left;
                ui.window()
                    .dispatch_event(WindowEvent::PointerMoved { position });
                ui.window()
                    .dispatch_event(WindowEvent::PointerPressed { position, button });
                ui.window()
                    .dispatch_event(WindowEvent::PointerReleased { position, button });
                settle();
                if target != "Share address" {
                    for _ in 0..80 {
                        if focused(&ui) == target {
                            break;
                        }
                        ui.window().dispatch_event(WindowEvent::KeyPressed {
                            text: slint::platform::Key::Tab.into(),
                        });
                        ui.window().dispatch_event(WindowEvent::KeyReleased {
                            text: slint::platform::Key::Tab.into(),
                        });
                        settle();
                    }
                }
                assert_eq!(focused(&ui), target);
                let role = if target == "Share address" {
                    AccessibleRole::TextInput
                } else {
                    AccessibleRole::Button
                };
                let item = control(&ui, role, target);
                let ring = item
                    .visit_descendants(|child| {
                        if child
                            .downcast::<i_slint_core::items::BasicBorderRectangle>()
                            .is_some_and(|rect| rect.as_pin_ref().border_width().get() == 2.)
                        {
                            core::ops::ControlFlow::Break(child.clone())
                        } else {
                            core::ops::ControlFlow::Continue(())
                        }
                    })
                    .expect("actual exterior focus ring");
                let tint = ring
                    .downcast::<i_slint_core::items::BasicBorderRectangle>()
                    .unwrap()
                    .as_pin_ref()
                    .border_color();
                let color = tint.color();
                assert!(
                    contrast(color, ui.global::<Theme>().get_shell()) >= 3.,
                    "actual {target} ring {appearance}/{accent}"
                );
            }
        }
    }
    ui.hide().unwrap();
}

#[test]
fn review_active_cleanup_error_text_has_precedence_over_testing() {
    let (ui, mut state) = fixture();
    let mut s = running();
    s.diagnostics.status.enabled = true;
    s.diagnostics.status.running = true;
    ui.set_diagnostics_visible(true);
    update(&mut state, &ui, s.clone(), 0);
    for (action, key) in [
        (
            DiagnosticAction::Cancel,
            share_native_slint::presentation::TextKey::DiagnosticCancelError,
        ),
        (
            DiagnosticAction::Close,
            share_native_slint::presentation::TextKey::DiagnosticCloseError,
        ),
    ] {
        state.diagnostic_pending.begin(20, action);
        s.diagnostics.problem = Some("safe failure".into());
        update(&mut state, &ui, s.clone(), 20);
        for _ in 0..5 {
            ui.window().dispatch_event(WindowEvent::PointerScrolled {
                position: slint::LogicalPosition::new(500., 400.),
                delta_x: 0.,
                delta_y: -120.,
            });
            settle();
        }
        actual_text(
            &ui,
            share_native_slint::presentation::text(Locale::English, key),
        );
    }
    ui.hide().unwrap();
}

#[test]
fn review_eighty_character_name_keeps_real_text_layout_inside_brand_hit_region() {
    let (ui, _state) = fixture();
    let name = "A memorable product name for sharing files across devices without extra software";
    assert_eq!(name.chars().count(), 80);
    ui.set_product_name(name.into());
    settle();
    let brand = control(&ui, AccessibleRole::Button, name);
    let text = actual_text(&ui, name);
    let info = text.borrow().as_ref().layout_info(
        i_slint_core::items::Orientation::Vertical,
        text.geometry().size.width,
        &text.window_adapter().unwrap(),
        &text,
    );
    assert!(
        text.geometry().size.height >= info.min,
        "wrapped text clipped: {:?} needs {}",
        text.geometry(),
        info.min
    );
    let origin = text.map_to_native_window(text.geometry().origin);
    let brand_origin = brand.map_to_native_window(brand.geometry().origin);
    assert!(
        origin.y >= brand_origin.y
            && origin.y + info.min <= brand_origin.y + brand.geometry().size.height,
        "full glyph layout outside brand hitregion"
    );
    let language = control(&ui, AccessibleRole::Combobox, "Language");
    let pos = language.map_to_native_window(language.geometry().center());
    assert!(pos.y > brand_origin.y + brand.geometry().size.height);
    ui.hide().unwrap();
}

fn font_size(item: &ItemRc) -> f32 {
    item.downcast::<i_slint_core::items::SimpleText>()
        .map(|text| text.as_pin_ref().font_size().get())
        .or_else(|| {
            item.downcast::<i_slint_core::items::ComplexText>()
                .map(|text| text.as_pin_ref().font_size().get())
        })
        .unwrap()
}
#[test]
fn desktop_balance_real_text_and_field_metrics_have_comfortable_sizes() {
    let (ui, _state) = fixture();
    assert_eq!(font_size(&actual_text(&ui, "Share a folder")), 20.);
    assert!(
        !ui.global::<Tr>().get_l().key_hint.is_empty(),
        "key consequences remain available to accessibility"
    );
    let field = control(&ui, AccessibleRole::TextInput, "Folder");
    assert!(field.geometry().size.height >= 40.);
    let input = field
        .visit_descendants(|item| {
            if item.downcast::<i_slint_core::items::TextInput>().is_some() {
                core::ops::ControlFlow::Break(item.clone())
            } else {
                core::ops::ControlFlow::Continue(())
            }
        })
        .unwrap();
    assert_eq!(
        input
            .downcast::<i_slint_core::items::TextInput>()
            .unwrap()
            .as_pin_ref()
            .font_size()
            .get(),
        15.
    );
    assert_eq!(font_size(&actual_text(&ui, "Start sharing")), 16.);
    assert_eq!(
        control(&ui, AccessibleRole::Combobox, "Language")
            .geometry()
            .size
            .height,
        40.
    );
    ui.hide().unwrap();
}

#[test]
fn readability_palette_keeps_neutral_materials_and_visible_field_boundaries() {
    let (ui, _state) = fixture();
    for appearance in [1, 2] {
        for accent in 0..4 {
            let theme = ui.global::<Theme>();
            theme.set_appearance(appearance);
            theme.set_accent_index(accent);
            settle();
            let paper = theme.get_paper();
            let spread = paper.red().max(paper.green()).max(paper.blue())
                - paper.red().min(paper.green()).min(paper.blue());
            assert!(
                spread <= 3,
                "paper should stay neutral across themes: {appearance}/{accent}"
            );
            assert!(
                contrast(theme.get_field_border(), theme.get_surface()) >= 3.,
                "field boundary on surface {appearance}/{accent}"
            );
            assert!(
                contrast(theme.get_field_border(), theme.get_paper()) >= 3.,
                "field boundary on paper {appearance}/{accent}"
            );
            assert!(contrast(theme.get_on_accent(), theme.get_accent()) >= 4.5);
            assert!(contrast(theme.get_shell_ink(), theme.get_shell()) >= 4.5);
        }
    }
    ui.hide().unwrap();
}

#[test]
fn desktop_balance_primary_follows_completed_inputs_in_the_setup_flow() {
    let (ui, _state) = fixture();
    let primary = control(&ui, AccessibleRole::Button, "Start sharing");
    let preset = control(&ui, AccessibleRole::RadioButton, "Allow file management");
    let key = control(&ui, AccessibleRole::TextInput, "Access key");
    let p = primary.map_to_native_window(primary.geometry().center());
    let last = preset.map_to_native_window(preset.geometry().center());
    let k = key.map_to_native_window(key.geometry().center());
    assert!(
        p.y > last.y + preset.geometry().size.height / 2.
            && p.y > k.y + key.geometry().size.height / 2.,
        "Start must follow inputs/presets: {p:?}, {last:?}, {k:?}"
    );
    assert!((280. ..550.).contains(&p.y), "primary at {p:?}");
    assert_eq!(primary.geometry().size.height, 48.);
    assert_eq!(font_size(&actual_text(&ui, "Share a folder")), 20.);
    assert_eq!(font_size(&actual_text(&ui, "Start sharing")), 16.);
    ui.hide().unwrap();
}

#[test]
fn desktop_balance_default_content_fits_without_manual_scroll_in_three_windows() {
    let (ui, mut state) = fixture();
    state.common = vec![
        (
            share_native_slint::folders::CommonFolder::Home,
            "public-home".into(),
        ),
        (
            share_native_slint::folders::CommonFolder::Desktop,
            "public-desktop".into(),
        ),
        (
            share_native_slint::folders::CommonFolder::Documents,
            "public-documents".into(),
        ),
        (
            share_native_slint::folders::CommonFolder::Downloads,
            "public-downloads".into(),
        ),
    ];
    for size in [(780., 600.), (1000., 780.), (817., 993.)] {
        ui.window()
            .set_size(slint::LogicalSize::new(size.0, size.1));
        for locale in [Locale::English, Locale::Simplified, Locale::Traditional] {
            state.locale = locale;
            state.render(&ui, true);
            for appearance in [1, 2] {
                for accent in 0..4 {
                    ui.global::<Theme>().set_appearance(appearance);
                    ui.global::<Theme>().set_accent_index(accent);
                    update(&mut state, &ui, snapshot(), 0);
                    let l = ui.global::<Tr>().get_l();
                    let primary = control(&ui, AccessibleRole::Button, &l.start);
                    let p = primary.map_to_native_window(primary.geometry().center());
                    let preset = control(&ui, AccessibleRole::RadioButton, &l.manageable);
                    let last = preset.map_to_native_window(preset.geometry().center());
                    assert!(
                        p.y > last.y + preset.geometry().size.height / 2.
                            && p.y + 24. <= size.1 - 8.,
                        "default Start {locale:?}/{size:?}: {p:?} after {last:?}"
                    );
                    assert_eq!(
                        control(&ui, AccessibleRole::Button, &l.common_folders)
                            .accessible_string_property(Property::Expanded)
                            .unwrap(),
                        "true"
                    );
                    update(&mut state, &ui, running(), 0);
                    for (role, label) in [
                        (AccessibleRole::TextInput, &l.address),
                        (AccessibleRole::Button, &l.copy_address),
                        (AccessibleRole::Button, &l.open_browser),
                    ] {
                        let item = control(&ui, role, label);
                        let p = item.map_to_native_window(item.geometry().center());
                        assert!(
                            p.y - item.geometry().size.height / 2. >= 64.
                                && p.y + item.geometry().size.height / 2. <= size.1 - 8.,
                            "initial {label} {size:?}: {p:?} {:?}",
                            item.geometry()
                        );
                    }
                    if size.0 == 1000. {
                        for chip in ui.get_permissions().iter() {
                            let label = format!("{}: {}", chip.text, chip.state);
                            let item = control(&ui, AccessibleRole::Text, &label);
                            let p = item.map_to_native_window(item.geometry().center());
                            assert!(p.y + item.geometry().size.height / 2. <= size.1 - 8.);
                        }
                    }
                }
            }
        }
    }
    ui.hide().unwrap();
}

#[test]
fn desktop_balance_all_presets_and_key_states_fit_initial_view() {
    let (ui, mut state) = fixture();
    for size in [(780., 600.), (1000., 780.), (817., 993.)] {
        ui.window()
            .set_size(slint::LogicalSize::new(size.0, size.1));
        for locale in [Locale::English, Locale::Simplified, Locale::Traditional] {
            state.locale = locale;
            state.render(&ui, true);
            let l = ui.global::<Tr>().get_l();
            for keyed in [false, true] {
                update(&mut state, &ui, snapshot(), 0);
                ui.set_key(if keyed { "PUBLIC-DUMMY" } else { "" }.into());
                for (index, label) in [&l.readonly, &l.uploadable, &l.manageable]
                    .into_iter()
                    .enumerate()
                {
                    control(&ui, AccessibleRole::RadioButton, label)
                        .accessible_action(&AccessibilityAction::Default);
                    settle();
                    ui.window().dispatch_event(WindowEvent::PointerScrolled {
                        position: slint::LogicalPosition::new(500., 300.),
                        delta_x: 0.,
                        delta_y: 10000.,
                    });
                    settle();
                    let primary = control(&ui, AccessibleRole::Button, &l.start);
                    let p = primary.map_to_native_window(primary.geometry().center());
                    let last = control(&ui, AccessibleRole::RadioButton, &l.manageable);
                    let lastp = last.map_to_native_window(last.geometry().center());
                    assert!(
                        p.y > lastp.y + last.geometry().size.height / 2.
                            && (280. ..550.).contains(&p.y)
                            && p.y + 24. <= size.1 - 8.,
                        "preset{index} keyed{keyed} {locale:?}/{size:?}: {p:?}"
                    );
                    assert_eq!(ui.get_draft_delete(), index == 2 && keyed);
                    let expected = match index {
                        0 => &l.readonly_detail,
                        1 => &l.uploadable_detail,
                        _ => &l.manageable_detail,
                    };
                    let choice = control(&ui, AccessibleRole::RadioButton, label);
                    assert!(
                        choice
                            .accessible_string_property(Property::Description)
                            .is_some_and(|description| description.contains(expected.as_str())),
                        "preset consequences stay accessible"
                    );
                }
            }
        }
    }
    ui.hide().unwrap();
}

#[test]
fn common_folders_stays_with_folder_selection_before_password_and_permissions() {
    let (ui, mut state) = fixture();
    state.common = vec![(
        share_native_slint::folders::CommonFolder::Home,
        "public-home".into(),
    )];
    state.render(&ui, true);
    settle();
    let chooser = control(&ui, AccessibleRole::Button, "Choose folder");
    let common = control(&ui, AccessibleRole::Button, "Common folders");
    let key = control(&ui, AccessibleRole::TextInput, "Access key");
    let choose = chooser.map_to_native_window(chooser.geometry().center());
    let field = control(&ui, AccessibleRole::TextInput, "Folder");
    let field_position = field.map_to_native_window(field.geometry().center());
    let folders = common.map_to_native_window(common.geometry().center());
    let password = key.map_to_native_window(key.geometry().center());
    assert!(
        folders.y < field_position.y
            && field_position.y - folders.y <= 50.
            && choose.y > field_position.y,
        "common folders and chooser must remain grouped around the folder field"
    );
    assert!(
        folders.y < password.y,
        "common folders must remain in the folder group"
    );
    ui.hide().unwrap();
}

#[test]
fn selected_compact_permission_focus_stays_inside_its_row() {
    let (ui, mut state) = fixture();
    let verify = |ui: &AppWindow, label: &str| {
        let item = control(ui, AccessibleRole::RadioButton, label);
        assert_eq!(focused(ui), label);
        assert_eq!(
            item.accessible_string_property(Property::Checked).unwrap(),
            "true"
        );
        let ring = item
            .visit_descendants(|child| {
                if child
                    .downcast::<i_slint_core::items::BasicBorderRectangle>()
                    .is_some_and(|rect| {
                        rect.as_pin_ref().border_width().get() == 2.
                            && rect.as_pin_ref().border_color().color().alpha() > 0
                    })
                {
                    core::ops::ControlFlow::Break(child.clone())
                } else {
                    core::ops::ControlFlow::Continue(())
                }
            })
            .expect("actual visible permission focus border");
        let bounds = item.geometry();
        let center = item.map_to_native_window(bounds.center());
        let ring_bounds = ring.geometry();
        let ring_center = ring.map_to_native_window(ring_bounds.center());
        assert!(
            ring_center.x - ring_bounds.size.width / 2. >= center.x - bounds.size.width / 2.
                && ring_center.x + ring_bounds.size.width / 2.
                    <= center.x + bounds.size.width / 2.
                && ring_center.y - ring_bounds.size.height / 2.
                    >= center.y - bounds.size.height / 2.
                && ring_center.y + ring_bounds.size.height / 2.
                    <= center.y + bounds.size.height / 2.,
            "selected {label} focus spills into adjacent painted rows: {ring_bounds:?} at {ring_center:?}, row {bounds:?} at {center:?}"
        );
        let color = ring
            .downcast::<i_slint_core::items::BasicBorderRectangle>()
            .unwrap()
            .as_pin_ref()
            .border_color()
            .color();
        assert!(contrast(color, ui.global::<Theme>().get_wash()) >= 3.);
    };
    for size in [(780., 600.), (1000., 780.), (817., 993.)] {
        ui.window()
            .set_size(slint::LogicalSize::new(size.0, size.1));
        for locale in [Locale::English, Locale::Simplified, Locale::Traditional] {
            state.locale = locale;
            state.render(&ui, true);
            let l = ui.global::<Tr>().get_l();
            for appearance in [1, 2] {
                for accent in 0..4 {
                    ui.global::<Theme>().set_appearance(appearance);
                    ui.global::<Theme>().set_accent_index(accent);
                    for (label, next) in [
                        (&l.readonly, &l.uploadable),
                        (&l.uploadable, &l.manageable),
                        (&l.manageable, &l.manageable),
                    ] {
                        let item = control(&ui, AccessibleRole::RadioButton, label);
                        let p = item.map_to_native_window(item.geometry().center());
                        let position = slint::LogicalPosition::new(p.x, p.y);
                        let button = slint::platform::PointerEventButton::Left;
                        ui.window()
                            .dispatch_event(WindowEvent::PointerPressed { position, button });
                        ui.window()
                            .dispatch_event(WindowEvent::PointerReleased { position, button });
                        settle();
                        verify(&ui, label);
                        ui.window().dispatch_event(WindowEvent::KeyPressed {
                            text: slint::platform::Key::RightArrow.into(),
                        });
                        ui.window().dispatch_event(WindowEvent::KeyReleased {
                            text: slint::platform::Key::RightArrow.into(),
                        });
                        settle();
                        verify(&ui, next);
                    }
                }
            }
        }
    }
    ui.hide().unwrap();
}
