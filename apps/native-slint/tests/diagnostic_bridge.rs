use share_host::{
    HostController, Interrupt, SessionCommand, SessionSnapshot, SharingPermissions, StartOptions,
};
use share_http::TransferState;
use share_native_slint::bridge::{Bridge, BridgeHandle, BridgeUpdate, CommandError};
use std::{
    io::{Read, Write},
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};

struct Fixture {
    bridge: Bridge,
    handle: BridgeHandle,
    updates: mpsc::Receiver<BridgeUpdate>,
    root: PathBuf,
    _temp: tempfile::TempDir,
}
impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("files");
        let web = temp.path().join("web");
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir_all(web.join("_next")).unwrap();
        std::fs::write(
            web.join("index.html"),
            "<!doctype html><title>Diagnostic bridge</title>",
        )
        .unwrap();
        std::fs::write(root.join("sample.bin"), vec![17; 10003]).unwrap();
        let file = std::fs::File::create(root.join("large.bin")).unwrap();
        file.set_len(70 * 1024 * 1024).unwrap();
        let (sender, updates) = mpsc::channel();
        let bridge = Bridge::spawn(
            HostController::new(web).with_live_permissions(),
            move |update| {
                let _ = sender.send(update);
            },
        )
        .unwrap();
        let handle = bridge.handle();
        Self {
            bridge,
            handle,
            updates,
            root,
            _temp: temp,
        }
    }
    fn until(&self, matches: impl Fn(&SessionSnapshot) -> bool) -> BridgeUpdate {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let update = self
                .updates
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("bridge must deliver the bounded real service transition");
            if matches(&update.snapshot) {
                return update;
            }
        }
    }
    fn command(&self, command: SessionCommand) -> BridgeUpdate {
        let id = self.handle.send(command).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let update = self
                .updates
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap();
            if update.completed_command >= id {
                return update;
            }
        }
    }
    fn start(&self) -> BridgeUpdate {
        let started = self.command(SessionCommand::StartWithPermissions {
            root: self.root.clone(),
            options: StartOptions::default(),
            permissions: SharingPermissions {
                upload: true,
                ..Default::default()
            },
        });
        assert!(started.snapshot.host.running);
        self.command(SessionCommand::SetDiagnosticMode(true));
        self.command(SessionCommand::SetDownloadBuffer(64));
        started
    }
}

// A service with no transfer dirty timer must still deliver diagnostic outcome
// and retain the launch watermark without another UI command.
#[test]
fn otherwise_idle_service_notifies_exact_completion_and_preserves_launch_watermark() {
    let f = Fixture::new();
    let started = f.start();
    let launch = f.command(SessionCommand::RunDiagnosticTest {
        path: "sample.bin".into(),
        connections: 4,
    });
    let done = if launch.snapshot.diagnostics.status.result.is_some() {
        launch.clone()
    } else {
        f.until(|state| state.diagnostics.status.result.is_some())
    };
    assert_eq!(done.completed_command, launch.completed_command);
    let report = done.snapshot.diagnostics.status.result.unwrap();
    assert_eq!(
        (report.bytes, report.buffer_kib, report.connections),
        (10003, 64, 4)
    );
    assert!(!done.snapshot.diagnostics.status.running);
    assert!(done.snapshot.diagnostics.problem.is_none());
    assert_eq!(
        done.snapshot.host.manager_url,
        started.snapshot.host.manager_url
    );
    let url = started.snapshot.host.manager_url.unwrap();
    let address = url.strip_prefix("http://").unwrap();
    drop(f.bridge);
    assert!(std::net::TcpStream::connect(address).is_err());
    assert_eq!(
        f.handle.send(SessionCommand::CancelDiagnosticTest),
        Err(CommandError::Closed)
    );
}

// Real sample launch, permissions, canceled Stop, Cancel and Disable retain
// the admitted PUT. The sample may finish between any of these commands;
// explicitly held active-network behavior is covered by host module tests.
#[test]
fn diagnostic_commands_preserve_permissions_and_original_upload_publication() {
    let f = Fixture::new();
    let started = f.start();
    let url = started.snapshot.host.manager_url.clone().unwrap();
    let address = url.strip_prefix("http://").unwrap();
    let mut upload = std::net::TcpStream::connect(address).unwrap();
    upload
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    upload.write_all(format!("PUT /api/v1/content?path=original.bin HTTP/1.1\r\nHost: {address}\r\nContent-Length: 6\r\nConnection: close\r\n\r\nabc").as_bytes()).unwrap();
    let admitted =
        f.until(|state| {
            state.transfers.records.iter().any(|r| {
                r.path == "original.bin" && r.bytes == 3 && r.state == TransferState::Active
            })
        });
    let original = admitted
        .snapshot
        .transfers
        .records
        .iter()
        .find(|r| r.path == "original.bin")
        .unwrap()
        .clone();
    let launched = f.command(SessionCommand::RunDiagnosticTest {
        path: "large.bin".into(),
        connections: 8,
    });
    assert!(launched.snapshot.diagnostics.problem.is_none());
    let revision = started.snapshot.policy.as_ref().unwrap().revision;
    let applied = f.command(SessionCommand::UpdatePermissions {
        expected_revision: revision,
        permissions: SharingPermissions::default(),
    });
    assert_eq!(
        applied.snapshot.policy.as_ref().unwrap().revision,
        revision + 1
    );
    assert_eq!(
        applied.snapshot.host.manager_url,
        started.snapshot.host.manager_url
    );
    assert_eq!(applied.snapshot.host.root, started.snapshot.host.root);
    assert_eq!(applied.snapshot.endpoints, started.snapshot.endpoints);
    assert!(applied
        .snapshot
        .transfers
        .records
        .iter()
        .any(|r| r.id == original.id && r.state == TransferState::Active));
    let stop = f.command(SessionCommand::RequestStop);
    assert_eq!(stop.snapshot.confirmation, Some(Interrupt::Stop));
    let canceled_stop = f.command(SessionCommand::CancelInterrupt);
    assert!(canceled_stop.snapshot.host.running);
    assert_eq!(
        canceled_stop.snapshot.host.manager_url,
        started.snapshot.host.manager_url
    );
    let canceled_probe = f.command(SessionCommand::CancelDiagnosticTest);
    assert!(!canceled_probe.snapshot.diagnostics.status.running);
    let disabled = f.command(SessionCommand::SetDiagnosticMode(false));
    assert!(
        !disabled.snapshot.diagnostics.status.enabled
            && !disabled.snapshot.diagnostics.status.running
    );
    assert_eq!(disabled.snapshot.diagnostics.status.buffer_kib, 128);
    assert!(disabled.snapshot.diagnostics.status.result.is_none());
    assert!(disabled.snapshot.diagnostics.problem.is_none());
    let mut rejected = std::net::TcpStream::connect(address).unwrap();
    rejected
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    rejected.write_all(format!("PUT /api/v1/content?path=rejected.bin HTTP/1.1\r\nHost: {address}\r\nContent-Length: 1\r\nConnection: close\r\n\r\nx").as_bytes()).unwrap();
    let mut response = String::new();
    rejected.read_to_string(&mut response).unwrap();
    assert!(response.starts_with("HTTP/1.1 403"));
    upload.write_all(b"def").unwrap();
    response.clear();
    upload.read_to_string(&mut response).unwrap();
    assert!(response.starts_with("HTTP/1.1 201"));
    let published = f.until(|state| {
        state
            .transfers
            .records
            .iter()
            .any(|r| r.id == original.id && r.state == TransferState::Published)
    });
    let receipt = published
        .snapshot
        .transfers
        .records
        .iter()
        .find(|r| r.id == original.id)
        .unwrap();
    assert_eq!(receipt.bytes, 6);
    assert_eq!(receipt.policy_revision, original.policy_revision);
    assert_eq!(
        std::fs::read(f.root.join("original.bin")).unwrap(),
        b"abcdef"
    );
    f.command(SessionCommand::RequestStop);
    let stopped = f.command(SessionCommand::ConfirmInterrupt);
    assert!(!stopped.snapshot.host.running && !stopped.snapshot.diagnostics.status.running);
    assert!(std::net::TcpStream::connect(address).is_err());
}

#[test]
fn dropping_bridge_after_launch_releases_listener_and_staged_upload() {
    let f = Fixture::new();
    let started = f.start();
    let url = started.snapshot.host.manager_url.unwrap();
    let address = url.strip_prefix("http://").unwrap();
    let mut upload = std::net::TcpStream::connect(address).unwrap();
    upload.write_all(format!("PUT /api/v1/content?path=unpublished.bin HTTP/1.1\r\nHost: {address}\r\nContent-Length: 6\r\nConnection: close\r\n\r\nabc").as_bytes()).unwrap();
    f.until(|state| state.transfers.active > 0);
    f.command(SessionCommand::RunDiagnosticTest {
        path: "large.bin".into(),
        connections: 8,
    });
    let began = Instant::now();
    drop(f.bridge);
    assert!(
        began.elapsed() < Duration::from_secs(3),
        "shutdown waited on the probe timeout"
    );
    assert!(std::net::TcpStream::connect(address).is_err());
    assert!(!f.root.join("unpublished.bin").exists());
    assert_eq!(
        std::fs::read_dir(f.root.join("INOUTTMP")).unwrap().count(),
        0
    );
    assert_eq!(
        f.handle.send(SessionCommand::CancelDiagnosticTest),
        Err(CommandError::Closed)
    );
}

// A rejected HEAD creates no transfer receipt/dirty signal. Diagnostic outcome
// must wake the bridge itself, including completion just after launch.
#[test]
fn unavailable_sample_completion_wakes_bridge_without_any_transfer_notification() {
    let f = Fixture::new();
    f.start();
    let launch = f.command(SessionCommand::RunDiagnosticTest {
        path: "missing.bin".into(),
        connections: 1,
    });
    let done = if launch.snapshot.diagnostics.problem.is_some() {
        launch.clone()
    } else {
        f.until(|state| state.diagnostics.problem.is_some())
    };
    assert_eq!(done.completed_command, launch.completed_command);
    assert!(!done.snapshot.diagnostics.status.running);
    assert!(done.snapshot.diagnostics.status.result.is_none());
    assert!(done.snapshot.transfers.records.is_empty());
    assert!(done
        .snapshot
        .diagnostics
        .problem
        .unwrap()
        .contains("access is denied"));
}

#[test]
fn confirmed_stop_after_launch_clears_sample_before_restart_publishes_new_outcome() {
    let f = Fixture::new();
    let started = f.start();
    let old_url = started.snapshot.host.manager_url.unwrap();
    let address = old_url.strip_prefix("http://").unwrap();
    f.command(SessionCommand::RunDiagnosticTest {
        path: "large.bin".into(),
        connections: 8,
    });
    f.command(SessionCommand::RequestStop);
    let stopped = f.command(SessionCommand::ConfirmInterrupt);
    assert!(!stopped.snapshot.host.running && !stopped.snapshot.diagnostics.status.running);
    assert!(stopped.snapshot.diagnostics.status.result.is_none());
    assert!(stopped.snapshot.diagnostics.problem.is_none());
    assert!(std::net::TcpStream::connect(address).is_err());
    let restarted = f.start();
    assert!(restarted.snapshot.diagnostics.status.result.is_none());
    let launch = f.command(SessionCommand::RunDiagnosticTest {
        path: "sample.bin".into(),
        connections: 2,
    });
    let done = if launch.snapshot.diagnostics.status.result.is_some() {
        launch
    } else {
        f.until(|state| state.diagnostics.status.result.is_some())
    };
    let report = done.snapshot.diagnostics.status.result.unwrap();
    assert_eq!((report.bytes, report.connections), (10003, 2));
}
