use super::{begin_shutdown, close_manager, NativeState};
use std::sync::{
    atomic::{AtomicBool, AtomicU8, Ordering},
    Arc,
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

pub(super) struct TrayState {
    pub enabled: AtomicBool,
    running: AtomicBool,
    locale: AtomicU8,
    open: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
    status: MenuItem<tauri::Wry>,
    stop: MenuItem<tauri::Wry>,
}
fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}
pub(super) fn install(app: &AppHandle) -> tauri::Result<()> {
    let name = share_domain::Product::default().name;
    let initial = format!("{name} · Stopped");
    let status = MenuItem::with_id(app, "state", &initial, false, None::<&str>)?;
    let open = MenuItem::with_id(app, "show", format!("Open {name}"), true, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", "Stop sharing", false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&status, &open, &stop, &quit])?;
    let enabled = share_storage::BackgroundPreference::new(app.path().app_config_dir()?).load();
    let mut builder = TrayIconBuilder::with_id("sharing")
        .menu(&menu)
        .tooltip(&initial)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show(app),
            "quit" => begin_shutdown(app),
            "stop" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let state = Arc::clone(&app.state::<Arc<NativeState>>());
                    let _platform = state.platform_transition.lock().await;
                    let _transition = state.transition.lock().await;
                    let _ = state.host.stop().await;
                    let _ = close_manager(&app);
                    update(&app, &state.host.status().await);
                });
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(event, TrayIconEvent::DoubleClick { .. }) {
                show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    app.manage(TrayState {
        enabled: AtomicBool::new(enabled),
        running: AtomicBool::new(false),
        locale: AtomicU8::new(0),
        open,
        quit,
        status,
        stop,
    });
    Ok(())
}
pub(super) fn update(app: &AppHandle, status: &share_host::HostStatus) {
    let Some(state) = app.try_state::<TrayState>() else {
        return;
    };
    if state.running.swap(status.running, Ordering::AcqRel) == status.running {
        return;
    }
    refresh(app, &state, status.running);
}
fn refresh(app: &AppHandle, state: &TrayState, running: bool) {
    let (active, stopped, open, stop, quit) = match state.locale.load(Ordering::Acquire) {
        1 => ("共享中", "已停止", "打开", "停止共享", "退出"),
        2 => ("共享中", "已停止", "開啟", "停止共享", "結束"),
        _ => ("Sharing", "Stopped", "Open", "Stop sharing", "Quit"),
    };
    let name = share_domain::Product::default().name;
    let label = format!("{} · {}", name, if running { active } else { stopped });
    let _ = state.status.set_text(&label);
    let _ = state.open.set_text(format!("{open} {name}"));
    let _ = state.stop.set_text(stop);
    let _ = state.quit.set_text(quit);
    let _ = state.stop.set_enabled(running);
    if let Some(tray) = app.tray_by_id("sharing") {
        let _ = tray.set_tooltip(Some(&label));
    }
}
pub(super) fn set_locale(app: &AppHandle, locale: &str) {
    if let Some(state) = app.try_state::<TrayState>() {
        state.locale.store(
            match locale {
                "zh-Hans" => 1,
                "zh-Hant" => 2,
                _ => 0,
            },
            Ordering::Release,
        );
        refresh(app, &state, state.running.load(Ordering::Acquire));
    }
}

pub(super) fn hide_on_close(app: &AppHandle) -> bool {
    if !app
        .try_state::<TrayState>()
        .is_some_and(|state| state.enabled.load(Ordering::Acquire))
    {
        return false;
    }
    app.get_webview_window("main")
        .is_some_and(|window| window.hide().is_ok())
}
