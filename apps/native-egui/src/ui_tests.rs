use super::*;
use egui::{epaint::Shape, Event, FullOutput, Pos2, RawInput, Rect, Vec2};

fn fixture() -> App {
    let host = HostController::new_embedded(web::bundle().unwrap()).with_live_permissions();
    let state = share_host::HostSession::new(HostController::new_embedded(web::bundle().unwrap()))
        .snapshot();
    let updates = Arc::new(share_native_slint::updates::Latest::default());
    App {
        desktop_status: None,
        status_attempted: true,
        bridge: Arc::new(Bridge::spawn(host, |_| {}).unwrap()),
        updates,
        state: Some(state),
        pending: None,
        folder: "/Users/example/Downloads".into(),
        key: String::new(),
        permissions: SharingPermissions::default(),
        tools: true,
        saved_tools: true,
        page: Page::Share,
        activity_access: false,
        editor: None,
        editor_focus: true,
        notice: None,
        shared_draft: String::new(),
        shared_revision: None,
        port: 7100,
        dark: false,
        appearance: 1,
        close_action: settings::CloseAction::Ask,
        saved_close_action: settings::CloseAction::Ask,
        close_prompt: false,
        remember_close: false,
        hide_after_cancel: false,
        quit_after_confirmation: false,
        primary: String::new(),
        qr: None,
        picker: None,
        selected_files: vec![],
        picking_files: false,
        error: None,
        product: serde_json::json!({"name":"inout","version":"0.1.2"}),
        common_folders: vec![(
            "Downloads".into(),
            PathBuf::from("/Users/example/Downloads"),
        )],
        preference_path: None,
        saved_preferences: Preferences::default(),
        failed_preferences: None,
        reduce_motion: true,
        visible_page: Page::Share,
        page_changed_at: std::time::Instant::now(),
    }
}
fn frame(
    app: &mut App,
    ctx: &egui::Context,
    size: Vec2,
    mobile: bool,
    events: Vec<Event>,
) -> FullOutput {
    let mut output = ctx.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| app.render(ui, mobile),
    );
    output.textures_delta.clear();
    output
}
fn texts(output: &FullOutput) -> Vec<(String, Rect, Rect)> {
    fn walk(shape: &Shape, clip: Rect, out: &mut Vec<(String, Rect, Rect)>) {
        match shape {
            Shape::Text(text) => out.push((
                text.galley.text().into(),
                Rect::from_min_size(text.pos, text.galley.size()),
                clip,
            )),
            Shape::Vec(shapes) => {
                for shape in shapes {
                    walk(shape, clip, out)
                }
            }
            _ => {}
        }
    }
    let mut out = vec![];
    for shape in &output.shapes {
        walk(&shape.shape, shape.clip_rect, &mut out)
    }
    out
}
fn label(output: &FullOutput, value: &str) -> Rect {
    texts(output)
        .into_iter()
        .find(|(text, rect, clip)| text == value && clip.contains_rect(*rect))
        .unwrap_or_else(|| panic!("visible label missing: {value}"))
        .1
}
fn click(app: &mut App, ctx: &egui::Context, size: Vec2, mobile: bool, point: Pos2) {
    frame(
        app,
        ctx,
        size,
        mobile,
        vec![
            Event::PointerMoved(point),
            Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    frame(
        app,
        ctx,
        size,
        mobile,
        vec![Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
}

#[test]
fn real_primary_action_and_navigation_stay_visible_at_phone_and_desktop_sizes() {
    for (size, mobile) in [
        (Vec2::new(360., 640.), true),
        (Vec2::new(390., 844.), true),
        (Vec2::new(560., 520.), false),
        (Vec2::new(1000., 740.), false),
    ] {
        let ctx = egui::Context::default();
        let mut app = fixture();
        frame(&mut app, &ctx, size, mobile, vec![]);
        let output = frame(&mut app, &ctx, size, mobile, vec![]);
        let start = label(&output, "Start sharing");
        let settings = label(&output, "Settings");
        assert!(start.bottom() < size.y);
        if mobile {
            assert!(settings.top() > size.y - 80.);
            assert!(start.bottom() < settings.top());
        }
        click(&mut app, &ctx, size, mobile, settings.center());
        assert_eq!(app.page, Page::Settings);
        assert!(app.pending.is_none());
        let output = frame(&mut app, &ctx, size, mobile, vec![]);
        label(&output, "Language");
    }
}

#[test]
fn activity_navigation_does_not_start_a_session_and_keeps_empty_records_clear() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let size = Vec2::new(1000., 740.);
    frame(&mut app, &ctx, size, false, vec![]);
    let output = frame(&mut app, &ctx, size, false, vec![]);
    click(
        &mut app,
        &ctx,
        size,
        false,
        label(&output, "Activity").center(),
    );
    assert_eq!(app.page, Page::Activity);
    assert!(app.pending.is_none());
    let output = frame(&mut app, &ctx, size, false, vec![]);
    label(&output, "No transfers yet");
    click(
        &mut app,
        &ctx,
        size,
        false,
        label(&output, "Access records").center(),
    );
    let output = frame(&mut app, &ctx, size, false, vec![]);
    label(&output, "No requests yet");
}

#[test]
fn modal_blocks_start_and_cancel_preserves_key_and_folder_drafts() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let size = Vec2::new(1000., 740.);
    frame(&mut app, &ctx, size, false, vec![]);
    let output = frame(&mut app, &ctx, size, false, vec![]);
    let start = label(&output, "Start sharing");
    app.editor = Some(views::Editor::Key("unsaved".into()));
    frame(&mut app, &ctx, size, false, vec![]);
    click(&mut app, &ctx, size, false, start.center());
    assert!(app.pending.is_none());
    assert!(app.key.is_empty());
    // An outside click dismisses a modal; an explicit Cancel has the same draft semantics.
    app.editor = Some(views::Editor::Folder("/changed".into()));
    frame(&mut app, &ctx, size, false, vec![]);
    let output = frame(&mut app, &ctx, size, false, vec![]);
    click(
        &mut app,
        &ctx,
        size,
        false,
        label(&output, "Cancel").center(),
    );
    assert!(app.editor.is_none());
    assert_eq!(app.folder, "/Users/example/Downloads");
    assert!(app.pending.is_none());
}

#[test]
fn active_share_puts_connection_first_and_stop_above_mobile_navigation() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let size = Vec2::new(390., 844.);
    let state = app.state.as_mut().unwrap();
    state.host.running = true;
    state.host.root = Some(app.folder.clone());
    state.endpoints = vec![share_host::ShareEndpoint {
        url: "http://192.168.1.2:7100".into(),
        interface: "wlan0".into(),
        kind: share_host::LinkKind::Wifi,
    }];
    frame(&mut app, &ctx, size, true, vec![]);
    let output = frame(&mut app, &ctx, size, true, vec![]);
    label(&output, "Connect a device");
    assert!(label(&output, "Stop sharing").bottom() < label(&output, "Settings").top());
    let address = label(&output, "http://192.168.1.2:7100");
    let mut previous_right = address.right();
    for name in ["Copy link", "Open in browser", "QR code"] {
        let rect = ctx
            .data(|data| data.get_temp::<Rect>(egui::Id::unique(name)))
            .unwrap();
        assert!(rect.left() > previous_right);
        assert!((rect.center().y - address.center().y).abs() < 3.);
        assert!(rect.right() <= size.x);
        previous_right = rect.right();
    }
    click(
        &mut app,
        &ctx,
        size,
        true,
        ctx.data(|d| d.get_temp::<Rect>(egui::Id::unique("QR code")))
            .unwrap()
            .center(),
    );
    assert_eq!(app.qr.as_deref(), Some("http://192.168.1.2:7100"));
    assert!(app.pending.is_none());
}

#[test]
fn icon_actions_keep_actual_urls_and_accessibility_names() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let size = Vec2::new(1000., 740.);
    let state = app.state.as_mut().unwrap();
    state.host.running = true;
    state.host.root = Some(app.folder.clone());
    state.endpoints = vec![share_host::ShareEndpoint {
        url: "http://192.168.1.2:7100".into(),
        interface: "wlan0".into(),
        kind: share_host::LinkKind::Wifi,
    }];
    frame(&mut app, &ctx, size, false, vec![]);
    frame(&mut app, &ctx, size, false, vec![]);
    let copy = ctx
        .data(|d| d.get_temp::<Rect>(egui::Id::unique("Copy link")))
        .unwrap();
    let address = label(
        &frame(&mut app, &ctx, size, false, vec![]),
        "http://192.168.1.2:7100",
    );
    assert!(copy.left() > address.right());
    assert!((copy.center().y - address.center().y).abs() < 3.);
    click(&mut app, &ctx, size, false, copy.center());
    assert!(app.notice.is_some());
    assert!(app.pending.is_none());
    let browser = ctx
        .data(|d| d.get_temp::<Rect>(egui::Id::unique("Open in browser")))
        .unwrap();
    assert!(browser.left() > copy.right());
    frame(
        &mut app,
        &ctx,
        size,
        false,
        vec![
            Event::PointerMoved(browser.center()),
            Event::PointerButton {
                pos: browser.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    let output = frame(
        &mut app,
        &ctx,
        size,
        false,
        vec![Event::PointerButton {
            pos: browser.center(),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    assert!(output.platform_output.commands.iter().any(|command|matches!(command,egui::OutputCommand::OpenUrl(url) if url.url=="http://192.168.1.2:7100")));
}

#[test]
fn tools_page_defaults_on_and_an_explicit_disabled_choice_survives_restart() {
    assert!(settings::load_tools(None));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.conf");
    std::fs::write(&path, "locale=en\n").unwrap();
    assert!(settings::load_tools(Some(&path)));
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.preference_path = Some(path.clone());
    let size = Vec2::new(1000., 740.);
    frame(&mut app, &ctx, size, false, vec![]);
    frame(&mut app, &ctx, size, false, vec![]);
    let control = ctx
        .data(|data| data.get_temp::<Rect>(egui::Id::unique("Enable tools page")))
        .unwrap();
    click(&mut app, &ctx, size, false, control.center());
    assert!(!app.tools);
    assert!(!settings::load_tools(Some(&path)));
    click(&mut app, &ctx, size, false, control.center());
    assert!(app.tools);
    assert!(settings::load_tools(Some(&path)));
}

#[test]
fn runtime_icon_uses_the_shared_tauri_resource() {
    let icon = app_icon();
    assert_eq!(icon.rgba[3], 0, "desktop icon corners must be transparent");
    assert_eq!(
        icon.rgba.len(),
        icon.width as usize * icon.height as usize * 4
    );
    assert!(icon.width >= 128 && icon.height >= 128);
    assert!(icon
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[3] > 0));
}

#[test]
fn desktop_start_sits_beside_selection_and_quick_folders_are_labelled_controls() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.common_folders
        .push(("Pictures".into(), PathBuf::from("/Users/example/Pictures")));
    let size = Vec2::new(1100., 800.);
    frame(&mut app, &ctx, size, false, vec![]);
    let output = frame(&mut app, &ctx, size, false, vec![]);
    let selection = label(&output, "Selection");
    let start = label(&output, "Start sharing");
    assert!(start.left() > selection.right());
    assert!(start.top() < selection.top() + 100.);
    label(&output, "Quick folders");
    click(
        &mut app,
        &ctx,
        size,
        false,
        label(&output, "Pictures").center(),
    );
    assert_eq!(app.folder, "/Users/example/Pictures");
    assert!(app.pending.is_none());
}

#[test]
fn desktop_qr_expands_and_moves_stop_down_without_blocking_host_state() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.reduce_motion = false;
    let size = Vec2::new(1100., 800.);
    frame(&mut app, &ctx, size, false, vec![]);
    frame(&mut app, &ctx, size, false, vec![]);
    let state = app.state.as_mut().unwrap();
    state.host.running = true;
    state.host.root = Some(app.folder.clone());
    state.endpoints = vec![share_host::ShareEndpoint {
        url: "http://192.168.1.2:7100".into(),
        interface: "wlan0".into(),
        kind: share_host::LinkKind::Wifi,
    }];
    let first = frame(&mut app, &ctx, size, false, vec![]);
    let first_qr = ctx
        .data(|data| data.get_temp::<Rect>(egui::Id::unique("connection-qr")))
        .unwrap();
    let first_stop = label(&first, "Stop sharing");
    for _ in 0..30 {
        frame(&mut app, &ctx, size, false, vec![]);
    }
    let settled = frame(&mut app, &ctx, size, false, vec![]);
    let final_qr = ctx
        .data(|data| data.get_temp::<Rect>(egui::Id::unique("connection-qr")))
        .unwrap();
    assert!(final_qr.width() > first_qr.width());
    assert!(label(&settled, "Stop sharing").top() > first_stop.top());
    assert!(app.state.as_ref().unwrap().host.running);
    assert!(app.pending.is_none());
}

#[test]
fn failed_settings_are_not_retried_each_frame_and_can_be_retried_explicitly() {
    let directory = tempfile::tempdir().unwrap();
    let blocker = directory.path().join("blocked");
    std::fs::write(&blocker, "file").unwrap();
    let path = blocker.join("settings.conf");
    let mut app = fixture();
    app.preference_path = Some(path.clone());
    app.tools = false;
    app.save_preferences();
    assert!(app.failed_preferences.is_some());
    app.error = None;
    app.save_preferences();
    assert!(app.error.is_none());
    let ctx = egui::Context::default();
    app.page = Page::Activity;
    frame(&mut app, &ctx, Vec2::new(1000., 740.), false, vec![]);
    let output = frame(&mut app, &ctx, Vec2::new(1000., 740.), false, vec![]);
    label(&output, "Retry saving settings");
    std::fs::remove_file(&blocker).unwrap();
    std::fs::create_dir(&blocker).unwrap();
    app.error = Some("Settings could not be saved.".into());
    app.failed_preferences = None;
    app.save_preferences();
    assert!(app.failed_preferences.is_none());
    assert!(app.error.is_none());
    assert!(!settings::load_tools(Some(&path)));
}

#[test]
fn close_choice_cancel_keeps_service_and_remembered_modes_roundtrip_without_keys() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let size = Vec2::new(1000., 740.);
    app.close_prompt = true;
    frame(&mut app, &ctx, size, false, vec![]);
    let output = frame(&mut app, &ctx, size, false, vec![]);
    click(
        &mut app,
        &ctx,
        size,
        false,
        label(&output, "Cancel").center(),
    );
    assert!(!app.close_prompt);
    assert!(app.pending.is_none());
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("preferences.conf");
    for action in [
        settings::CloseAction::Ask,
        settings::CloseAction::Background,
        settings::CloseAction::Exit,
    ] {
        settings::save(&Preferences::default(), action, true, &path).unwrap();
        assert_eq!(settings::CloseAction::load(Some(&path), false), action);
        assert!(!std::fs::read_to_string(&path).unwrap().contains("key="));
    }
}

#[test]
fn text_roles_and_primary_buttons_keep_readable_contrast() {
    fn luminance(color: Color32) -> f32 {
        let linear = |byte: u8| {
            let value = byte as f32 / 255.;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
    }
    fn ratio(a: Color32, b: Color32) -> f32 {
        let a = luminance(a);
        let b = luminance(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    for dark in [false, true] {
        let p = design::Palette::new(dark);
        for color in [p.text, p.secondary, p.accent, p.error] {
            assert!(ratio(color, p.surface) >= 4.5);
        }
    }
    assert!(ratio(Color32::WHITE, design::BLUE) >= 4.5);
}

#[test]
fn modal_uses_the_same_effective_theme_and_font_scale_as_mobile_content() {
    let ctx = egui::Context::default();
    ctx.set_theme(egui::Theme::Dark);
    let mut app = fixture();
    app.appearance = 1;
    app.editor = Some(views::Editor::Key(String::new()));
    let size = Vec2::new(390., 844.);
    frame(&mut app, &ctx, size, true, vec![]);
    let output = frame(&mut app, &ctx, size, true, vec![]);
    label(&output, "Cancel");
    label(&output, "Done");
    assert_eq!(ctx.theme(), egui::Theme::Light);
    assert_eq!(
        ctx.global_style().text_styles[&egui::TextStyle::Body].size,
        17.
    );
    assert_eq!(
        ctx.global_style().visuals.window_fill,
        design::Palette::new(false).surface
    );
}
