//! Native service status. Construct once on the running desktop UI thread.
use std::sync::{mpsc, Arc};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
#[derive(Clone, Copy)]
pub enum Action {
    Open,
    Stop,
    Quit,
}
pub struct DesktopStatus {
    tray: TrayIcon,
    status: MenuItem,
    stop: MenuItem,
    name: String,
    summary: String,
    events: mpsc::Receiver<Action>,
}
impl DesktopStatus {
    pub fn new(name: &str, wake: impl Fn() + Send + Sync + 'static) -> Result<Self, String> {
        let menu = Menu::new();
        let status = MenuItem::new("Stopped", false, None);
        let open = MenuItem::new("Open", true, None);
        let stop = MenuItem::new("Stop sharing", false, None);
        let quit = MenuItem::new("Quit", true, None);
        menu.append_items(&[&status, &open, &stop, &quit])
            .map_err(|e| e.to_string())?;
        let mut decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!(
            "../../desktop/src-tauri/icons/icon.png"
        )));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
        let mut data = vec![0; reader.output_buffer_size().ok_or("Icon too large")?];
        let frame = reader.next_frame(&mut data).map_err(|e| e.to_string())?;
        data.truncate(frame.buffer_size());
        let rgba = match frame.color_type {
            png::ColorType::Rgba => data,
            png::ColorType::Rgb => data
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2], 255])
                .collect(),
            _ => return Err("Application icon must use RGB or RGBA".into()),
        };
        let icon = Icon::from_rgba(rgba, frame.width, frame.height).map_err(|e| e.to_string())?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_icon(icon)
            .with_tooltip(name)
            .build()
            .map_err(|e| e.to_string())?;
        let (sender, events) = mpsc::channel();
        let wake = Arc::new(wake);
        let menu_sender = sender.clone();
        let menu_wake = wake.clone();
        let open_id = open.id().clone();
        let stop_id = stop.id().clone();
        let quit_id = quit.id().clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let action = if event.id == open_id {
                Some(Action::Open)
            } else if event.id == stop_id {
                Some(Action::Stop)
            } else if event.id == quit_id {
                Some(Action::Quit)
            } else {
                None
            };
            if let Some(action) = action {
                let _ = menu_sender.send(action);
                menu_wake();
            }
        }));
        let id = tray.id().clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if event.id() != &id {
                return;
            }
            // A single desktop click opens its native menu. Do not focus a
            // window while that menu is tracking. Linux Activate opens setup.
            if matches!(event, TrayIconEvent::DoubleClick { .. })
                || cfg!(target_os = "linux")
                    && matches!(
                        event,
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        }
                    )
            {
                let _ = sender.send(Action::Open);
                wake();
            }
        }));
        Ok(Self {
            tray,
            status,
            stop,
            name: name.to_owned(),
            summary: String::new(),
            events,
        })
    }
    pub fn update(&mut self, address: Option<&str>) {
        let summary = address.unwrap_or("Stopped");
        if self.summary == summary {
            return;
        }
        self.summary = summary.to_owned();
        self.status.set_text(summary);
        self.stop.set_enabled(address.is_some());
        let _ = self
            .tray
            .set_tooltip(Some(format!("{} — {}", self.name, summary)));
    }
    pub fn poll(&self) -> Vec<Action> {
        self.events.try_iter().take(32).collect()
    }
}
