#![cfg(feature = "gui")]

use i_slint_core::{
    accessibility::{
        nearest_accessible_item, AccessibilityAction, AccessibleStringProperty as Property,
    },
    item_tree::ItemRc,
    items::AccessibleRole,
    window::WindowInner,
};
use share_host::{
    HostController, HostSession, Interrupt, ProblemAction, ProblemReason, SessionCommand,
    SessionProblem, SharingPermissions,
};
use share_native_slint::{
    bridge::BridgeUpdate,
    presentation::{Locale, TextKey},
};
use slint::{
    platform::{Key, WindowEvent},
    ComponentHandle, Model,
};
use std::{cell::Cell, rc::Rc, time::Duration};

slint::include_modules!();
#[path = "../src/view.rs"]
#[allow(dead_code)]
mod view;
use view::{Pending, ViewState};

fn settle() {
    i_slint_backend_testing::mock_elapsed_time(Duration::ZERO);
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
    ui.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    let mut state = ViewState::new(Locale::English, true, true, vec![], &ui);
    state.render(&ui, true);
    ui.show().unwrap();
    control(&ui, AccessibleRole::Button, "Permissions")
        .accessible_action(&AccessibilityAction::Default);
    settle();
    (ui, state)
}

fn control(ui: &AppWindow, role: AccessibleRole, label: &str) -> ItemRc {
    ItemRc::new_root(WindowInner::from_pub(ui.window()).component())
        .visit_descendants(|item| {
            if item.accessible_role() == role
                && item
                    .accessible_string_property(Property::Label)
                    .is_some_and(|value| value == label)
            {
                core::ops::ControlFlow::Break(item.clone())
            } else {
                core::ops::ControlFlow::Continue(())
            }
        })
        .unwrap_or_else(|| panic!("actual compiled control missing: {label}"))
}

fn activate(ui: &AppWindow, role: AccessibleRole, label: &str) {
    control(ui, role, label).accessible_action(&AccessibilityAction::Default);
    settle();
}

fn flags(ui: &AppWindow) -> [bool; 4] {
    [
        ui.get_draft_upload(),
        ui.get_draft_manage(),
        ui.get_draft_rename(),
        ui.get_draft_delete(),
    ]
}

fn focused_label(ui: &AppWindow) -> String {
    WindowInner::from_pub(ui.window())
        .focus_item
        .borrow()
        .upgrade()
        .map(nearest_accessible_item)
        .and_then(|item| item.accessible_string_property(Property::Label))
        .map(|value| value.to_string())
        .unwrap_or_default()
}

fn focus_by_keyboard(ui: &AppWindow, label: &str) {
    ui.invoke_focus_stop();
    for _ in 0..48 {
        if focused_label(ui) == label {
            return;
        }
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Tab.into(),
        });
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Tab.into(),
        });
        settle();
    }
    panic!("the compiled control did not receive keyboard focus: {label}");
}

fn running_snapshot(
    revision: u64,
    permissions: SharingPermissions,
    keyed: bool,
) -> share_host::SessionSnapshot {
    let mut snapshot = HostSession::new(HostController::new("unopened-web".into())).snapshot();
    snapshot.host.running = true;
    snapshot.policy = Some(share_http::PolicyStatus {
        revision,
        permissions: permissions.into(),
        auth_required: keyed,
    });
    snapshot
}

#[test]
fn actual_toggles_are_independent_and_presets_are_only_defaults() {
    let (ui, _state) = fixture();
    activate(&ui, AccessibleRole::Switch, "Manage files");
    assert_eq!(flags(&ui), [false, true, false, false]);
    assert_eq!(
        control(&ui, AccessibleRole::RadioButton, "View and download")
            .accessible_string_property(Property::Checked)
            .unwrap(),
        "false"
    );
    activate(&ui, AccessibleRole::Switch, "Rename");
    assert_eq!(flags(&ui), [false, true, true, false]);
    activate(&ui, AccessibleRole::Switch, "Delete");
    assert_eq!(flags(&ui), [false, true, true, false]);
    assert_eq!(
        control(&ui, AccessibleRole::Switch, "Delete")
            .accessible_string_property(Property::Enabled)
            .unwrap(),
        "false"
    );
    ui.set_key("PUBLIC-DUMMY".into());
    settle();
    activate(&ui, AccessibleRole::RadioButton, "Allow file management");
    assert_eq!(flags(&ui), [true, true, true, true]);
    activate(&ui, AccessibleRole::Switch, "Manage files");
    assert_eq!(flags(&ui), [true, false, true, true]);
    ui.set_key("".into());
    settle();
    assert_eq!(flags(&ui), [true, false, true, false]);
    activate(&ui, AccessibleRole::RadioButton, "Allow uploads");
    assert_eq!(flags(&ui), [true, false, false, false]);
    activate(&ui, AccessibleRole::RadioButton, "View and download");
    assert_eq!(flags(&ui), [false, false, false, false]);
    ui.hide().unwrap();
}

#[test]
fn apply_uses_explicit_callback_and_busy_confirmation_and_dirty_guards() {
    let (ui, mut state) = fixture();
    let snapshot = running_snapshot(8, SharingPermissions::default(), true);
    state.pending.begin(1, Pending::Start);
    state.apply(
        &ui,
        BridgeUpdate {
            snapshot: snapshot.clone(),
            completed_command: 1,
        },
    );
    settle();
    let calls = Rc::new(Cell::new(0));
    let observed = calls.clone();
    ui.on_apply_permissions(move || observed.set(observed.get() + 1));
    activate(&ui, AccessibleRole::Button, "Apply permissions");
    assert_eq!(calls.get(), 0);
    activate(&ui, AccessibleRole::Switch, "Rename");
    assert_eq!(flags(&ui), [false, false, true, false]);
    assert!(matches!(
        state.permissions_command(&ui),
        Some(SessionCommand::UpdatePermissions {
            expected_revision: 8,
            permissions: SharingPermissions {
                upload: false,
                manage: false,
                rename: true,
                delete: false
            }
        })
    ));
    activate(&ui, AccessibleRole::Button, "Apply permissions");
    assert_eq!(calls.get(), 1);
    ui.set_busy(true);
    settle();
    activate(&ui, AccessibleRole::Button, "Apply permissions");
    activate(&ui, AccessibleRole::Switch, "Upload");
    assert_eq!(calls.get(), 1);
    assert_eq!(flags(&ui), [false, false, true, false]);
    assert!(state.permissions_command(&ui).is_none());
    ui.set_busy(false);
    for interrupt in [Interrupt::Stop, Interrupt::Close] {
        let mut confirmation = snapshot.clone();
        confirmation.confirmation = Some(interrupt);
        state.apply(
            &ui,
            BridgeUpdate {
                snapshot: confirmation,
                completed_command: 1,
            },
        );
        settle();
        activate(&ui, AccessibleRole::Switch, "Upload");
        activate(&ui, AccessibleRole::Button, "Apply permissions");
        assert_eq!(calls.get(), 1);
        assert_eq!(flags(&ui), [false, false, true, false]);
        assert!(state.permissions_command(&ui).is_none());
        state.apply(
            &ui,
            BridgeUpdate {
                snapshot: snapshot.clone(),
                completed_command: 1,
            },
        );
        settle();
    }
    state.apply(
        &ui,
        BridgeUpdate {
            snapshot,
            completed_command: 1,
        },
    );
    settle();
    assert!(state.permissions_command(&ui).is_some());
    ui.hide().unwrap();
}

#[test]
fn passive_progress_never_loses_drafts_or_consumes_apply_completion_focus() {
    let (ui, mut state) = fixture();
    let snapshot = running_snapshot(8, SharingPermissions::default(), true);
    state.pending.begin(1, Pending::Start);
    state.apply(
        &ui,
        BridgeUpdate {
            snapshot: snapshot.clone(),
            completed_command: 1,
        },
    );
    settle();
    activate(&ui, AccessibleRole::Switch, "Rename");
    ui.global::<Theme>().set_accent_index(3);
    state.render(&ui, false);
    assert_eq!(flags(&ui), [false, false, true, false]);
    state.pending.begin(2, Pending::ApplyPermissions);
    ui.set_applying_permissions(true);
    state.apply(
        &ui,
        BridgeUpdate {
            snapshot: snapshot.clone(),
            completed_command: 1,
        },
    );
    settle();
    assert!(ui.get_busy());
    control(&ui, AccessibleRole::Button, "Applying permissions…");
    assert_eq!(flags(&ui), [false, false, true, false]);
    state.locale = Locale::Traditional;
    state.render(&ui, true);
    settle();
    assert_eq!(flags(&ui), [false, false, true, false]);
    control(&ui, AccessibleRole::Switch, "重新命名");
    state.locale = Locale::English;
    state.render(&ui, true);
    let accepted = running_snapshot(
        9,
        SharingPermissions {
            rename: true,
            ..Default::default()
        },
        true,
    );
    assert!(state.apply(
        &ui,
        BridgeUpdate {
            snapshot: accepted.clone(),
            completed_command: 2
        }
    ));
    settle();
    assert!(!ui.get_busy());
    assert!(!ui.get_permissions_dirty());
    assert!(matches!(state.notice, Some(TextKey::PermissionsApplied)));
    assert_eq!(focused_label(&ui), "Stop sharing");
    focus_by_keyboard(&ui, "Upload");
    settle();
    assert_eq!(focused_label(&ui), "Upload");
    state.apply(
        &ui,
        BridgeUpdate {
            snapshot: accepted,
            completed_command: 2,
        },
    );
    settle();
    assert_eq!(focused_label(&ui), "Upload");
    ui.hide().unwrap();
}

#[test]
fn ignored_apply_without_a_new_policy_revision_retains_editable_drafts() {
    let (ui, mut state) = fixture();
    let snapshot = running_snapshot(8, SharingPermissions::default(), true);
    state.pending.begin(1, Pending::Start);
    state.apply(
        &ui,
        BridgeUpdate {
            snapshot: snapshot.clone(),
            completed_command: 1,
        },
    );
    activate(&ui, AccessibleRole::Switch, "Upload");
    state.pending.begin(2, Pending::ApplyPermissions);
    assert!(!state.apply(
        &ui,
        BridgeUpdate {
            snapshot,
            completed_command: 2
        }
    ));
    settle();
    assert_eq!(flags(&ui), [true, false, false, false]);
    assert!(ui.get_permissions_dirty());
    assert!(state.notice.is_none());
    assert_eq!(focused_label(&ui), "Apply permissions");
    ui.hide().unwrap();
}

#[test]
fn failed_apply_keeps_the_draft_and_actual_policy_summary_and_returns_focus() {
    let (ui, mut state) = fixture();
    let actual = SharingPermissions {
        manage: true,
        ..Default::default()
    };
    let mut snapshot = running_snapshot(4, actual, true);
    state.pending.begin(1, Pending::Start);
    state.apply(
        &ui,
        BridgeUpdate {
            snapshot: snapshot.clone(),
            completed_command: 1,
        },
    );
    activate(&ui, AccessibleRole::Switch, "Rename");
    state.pending.begin(2, Pending::ApplyPermissions);
    snapshot.problem = Some(SessionProblem {
        action: ProblemAction::Permissions,
        reason: ProblemReason::Policy,
        detail: "rejected".into(),
    });
    assert!(!state.apply(
        &ui,
        BridgeUpdate {
            snapshot,
            completed_command: 2
        }
    ));
    settle();
    assert_eq!(flags(&ui), [false, true, true, false]);
    assert!(ui.get_permissions_dirty());
    assert!(!ui.get_busy());
    assert_eq!(focused_label(&ui), "Apply permissions");
    assert!(ui.get_problem().contains("permissions"));
    let chips: Vec<_> = ui
        .get_permissions()
        .iter()
        .map(|chip| (chip.text.to_string(), chip.on))
        .collect();
    assert!(chips.contains(&("Manage files".into(), true)));
    assert!(chips.contains(&("Rename".into(), false)));
    assert!(chips.contains(&("Delete".into(), false)));
    for label in [
        "View and download: allowed",
        "Upload: not allowed",
        "Manage files: allowed",
        "Rename: not allowed",
        "Delete: not allowed",
    ] {
        control(&ui, AccessibleRole::Text, label);
    }
    assert!(state.permissions_command(&ui).is_some());
    // Keyboard activation follows the same actual compiled Apply control.
    let calls = Rc::new(Cell::new(0));
    let observed = calls.clone();
    ui.on_apply_permissions(move || observed.set(observed.get() + 1));
    ui.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Return.into(),
    });
    ui.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Return.into(),
    });
    settle();
    assert_eq!(calls.get(), 1);
    ui.hide().unwrap();
}

#[test]
fn stopped_permission_editor_can_scroll_into_view_and_accept_real_pointer_input() {
    let (ui, _state) = fixture();
    ui.window().set_size(slint::LogicalSize::new(780., 600.));
    settle();
    let before = control(&ui, AccessibleRole::Switch, "Rename");
    let y_before = before.map_to_native_window(before.geometry().center()).y;
    for _ in 0..8 {
        ui.window().dispatch_event(WindowEvent::PointerScrolled {
            position: slint::LogicalPosition::new(240., 400.),
            delta_x: 0.,
            delta_y: -160.,
        });
        settle();
        let item = control(&ui, AccessibleRole::Switch, "Rename");
        let center = item.map_to_native_window(item.geometry().center());
        if (170. ..590.).contains(&center.y) {
            break;
        }
    }
    let item = control(&ui, AccessibleRole::Switch, "Rename");
    let center = item.map_to_native_window(item.geometry().center());
    assert!(
        center.y < y_before && (170. ..590.).contains(&center.y),
        "scroll must expose the actual toggle: {y_before} -> {}",
        center.y
    );
    let position = slint::LogicalPosition::new(center.x, center.y);
    let button = slint::platform::PointerEventButton::Left;
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    ui.window()
        .dispatch_event(WindowEvent::PointerPressed { position, button });
    ui.window()
        .dispatch_event(WindowEvent::PointerReleased { position, button });
    settle();
    assert_eq!(flags(&ui), [false, false, true, false]);
    ui.hide().unwrap();
}

#[test]
fn language_changes_relabel_actual_controls_and_preserve_independent_drafts() {
    let (ui, mut state) = fixture();
    let snapshot = running_snapshot(2, SharingPermissions::default(), true);
    state.pending.begin(1, Pending::Start);
    state.apply(
        &ui,
        BridgeUpdate {
            snapshot,
            completed_command: 1,
        },
    );
    activate(&ui, AccessibleRole::Switch, "Delete");
    for (locale, labels, apply, delete_state) in [
        (
            Locale::English,
            ["Upload", "Manage files", "Rename", "Delete"],
            "Apply permissions",
            "Delete: not allowed",
        ),
        (
            Locale::Simplified,
            ["上传", "管理文件", "重命名", "删除"],
            "应用权限",
            "删除: 不允许",
        ),
        (
            Locale::Traditional,
            ["上傳", "管理檔案", "重新命名", "刪除"],
            "套用權限",
            "刪除: 不允許",
        ),
    ] {
        state.locale = locale;
        state.render(&ui, true);
        settle();
        for label in labels {
            control(&ui, AccessibleRole::Switch, label);
        }
        control(&ui, AccessibleRole::Button, apply);
        control(&ui, AccessibleRole::Text, delete_state);
        assert_eq!(flags(&ui), [false, false, false, true]);
    }
    ui.hide().unwrap();
}
