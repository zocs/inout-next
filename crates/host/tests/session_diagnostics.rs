use share_host::{
    HostController, HostSession, Interrupt, SessionCommand, SharingPermissions, StartOptions,
};
use std::{path::PathBuf, time::Duration};

struct Fixture {
    session: HostSession,
    root: PathBuf,
    _temp: tempfile::TempDir,
}
impl Fixture {
    async fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("files");
        let web = temp.path().join("web");
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir_all(web.join("_next")).unwrap();
        std::fs::write(
            web.join("index.html"),
            "<!doctype html><title>Diagnostics</title>",
        )
        .unwrap();
        std::fs::write(root.join("sample.bin"), vec![29; 10003]).unwrap();
        let mut session = HostSession::new(HostController::new(web));
        session
            .apply(SessionCommand::SelectRoot(root.clone()))
            .await;
        Self {
            session,
            root,
            _temp: temp,
        }
    }
    async fn start(&mut self) {
        self.session
            .apply(SessionCommand::Start(StartOptions::default()))
            .await;
        self.session
            .apply(SessionCommand::SetDiagnosticMode(true))
            .await;
        self.session
            .apply(SessionCommand::SetDownloadBuffer(64))
            .await;
    }
    async fn run(&mut self) {
        tokio::time::timeout(
            Duration::from_secs(1),
            self.session.apply(SessionCommand::RunDiagnosticTest {
                path: "sample.bin".into(),
                connections: 4,
            }),
        )
        .await
        .expect("launch must return before the network sample");
    }
}

// Missing command validation must neither tune the actual service nor overwrite
// the independent folder/permission problem channel.
#[tokio::test]
async fn stopped_diagnostics_reject_mode_tuning_and_run_with_isolated_problems() {
    let mut f = Fixture::new().await;
    f.session
        .apply(SessionCommand::SelectRoot(f.root.join("missing")))
        .await;
    let folder_problem = f.session.snapshot().problem;
    for command in [
        SessionCommand::SetDiagnosticMode(true),
        SessionCommand::SetDownloadBuffer(64),
        SessionCommand::ResetDiagnosticSettings,
        SessionCommand::RunDiagnosticTest {
            path: "sample.bin".into(),
            connections: 1,
        },
    ] {
        f.session.apply(command).await;
        let state = f.session.snapshot();
        assert!(state.diagnostics.problem.is_some());
        assert_eq!(state.diagnostics.status.buffer_kib, 128);
        assert!(!state.diagnostics.status.enabled && !state.diagnostics.status.running);
        assert!(state.problem == folder_problem);
    }
    f.session
        .apply(SessionCommand::SetDiagnosticMode(false))
        .await;
    assert!(f.session.snapshot().diagnostics.problem.is_none());
    f.session.shutdown().await;
}

// A completion between launch and subscribing must still wake an idle owner;
// the real authenticated range client must publish its exact independent bytes.
#[tokio::test]
async fn launch_notifies_completion_without_polling_and_keeps_exact_sample_settings() {
    let mut f = Fixture::new().await;
    f.start().await;
    let mut changes = f.session.diagnostic_subscription();
    f.run().await;
    tokio::time::timeout(Duration::from_secs(2), changes.changed())
        .await
        .unwrap()
        .unwrap();
    f.session.observe().await;
    let state = f.session.snapshot();
    assert!(!state.diagnostics.status.running);
    assert!(state.diagnostics.problem.is_none());
    let report = state.diagnostics.status.result.unwrap();
    assert_eq!(
        (report.bytes, report.buffer_kib, report.connections),
        (10003, 64, 4)
    );
    assert!(report.duration_ms > 0.0 && report.mib_per_second.is_finite());
    let records = serde_json::to_string(&f.session.snapshot().diagnostics).unwrap();
    assert!(!records.contains("sample.bin"));
    assert!(!records.contains(f.root.to_str().unwrap()));
    f.session.shutdown().await;
}

#[tokio::test]
async fn duplicate_and_busy_settings_reject_without_mutating_owned_probe() {
    let mut f = Fixture::new().await;
    f.start().await;
    f.run().await;
    for command in [
        SessionCommand::RunDiagnosticTest {
            path: "sample.bin".into(),
            connections: 1,
        },
        SessionCommand::SetDownloadBuffer(16),
        SessionCommand::ResetDiagnosticSettings,
    ] {
        f.session.apply(command).await;
        let state = f.session.snapshot();
        assert!(state.diagnostics.problem.is_some());
        assert!(state.diagnostics.status.running);
        assert_eq!(state.diagnostics.status.buffer_kib, 64);
    }
    f.session.apply(SessionCommand::CancelDiagnosticTest).await;
    assert!(!f.session.snapshot().diagnostics.status.running);
    assert!(f.session.snapshot().host.running);
    f.session.shutdown().await;
}

#[tokio::test]
async fn invalid_buffer_path_and_connections_preserve_actual_settings() {
    let mut f = Fixture::new().await;
    f.start().await;
    for command in [
        SessionCommand::SetDownloadBuffer(17),
        SessionCommand::RunDiagnosticTest {
            path: "../sample.bin".into(),
            connections: 1,
        },
        SessionCommand::RunDiagnosticTest {
            path: "sample.bin".into(),
            connections: 3,
        },
    ] {
        f.session.apply(command).await;
        let state = f.session.snapshot();
        assert!(state.diagnostics.problem.is_some());
        assert_eq!(state.diagnostics.status.buffer_kib, 64);
        assert!(!state.diagnostics.status.running);
    }
    f.session
        .apply(SessionCommand::ResetDiagnosticSettings)
        .await;
    assert_eq!(f.session.snapshot().diagnostics.status.buffer_kib, 128);
    f.session.shutdown().await;
}

#[tokio::test]
async fn cancel_disable_stop_close_and_shutdown_join_before_restart() {
    for action in ["cancel", "disable", "stop", "close", "shutdown"] {
        let mut f = Fixture::new().await;
        f.start().await;
        f.run().await;
        match action {
            "cancel" => f.session.apply(SessionCommand::CancelDiagnosticTest).await,
            "disable" => {
                f.session
                    .apply(SessionCommand::SetDiagnosticMode(false))
                    .await
            }
            "stop" | "close" => {
                f.session
                    .apply(if action == "stop" {
                        SessionCommand::RequestStop
                    } else {
                        SessionCommand::RequestClose
                    })
                    .await;
                f.session.apply(SessionCommand::ConfirmInterrupt).await;
            }
            "shutdown" => f.session.shutdown().await,
            _ => unreachable!(),
        }
        let state = f.session.snapshot();
        assert!(!state.diagnostics.status.running, "{action}");
        assert!(state.diagnostics.status.result.is_none(), "{action}");
        if action == "cancel" {
            assert!(state.host.running && state.diagnostics.status.enabled);
            assert!(state
                .diagnostics
                .problem
                .as_ref()
                .unwrap()
                .contains("canceled"));
        } else {
            assert!(!state.diagnostics.status.enabled);
            assert_eq!(state.diagnostics.status.buffer_kib, 128);
            assert!(state.diagnostics.problem.is_none());
        }
        if action == "stop" {
            f.start().await;
            f.run().await;
            let mut changes = f.session.diagnostic_subscription();
            tokio::time::timeout(Duration::from_secs(2), changes.changed())
                .await
                .unwrap()
                .unwrap();
            f.session.observe().await;
            assert_eq!(
                f.session
                    .snapshot()
                    .diagnostics
                    .status
                    .result
                    .unwrap()
                    .bytes,
                10003
            );
        }
        f.session.shutdown().await;
    }
}

#[tokio::test]
async fn canceled_interrupt_preserves_probe_and_pending_interrupt_denies_launch_and_tuning() {
    let mut f = Fixture::new().await;
    f.start().await;
    f.run().await;
    for interrupt in [Interrupt::Stop, Interrupt::Close] {
        f.session
            .apply(if interrupt == Interrupt::Stop {
                SessionCommand::RequestStop
            } else {
                SessionCommand::RequestClose
            })
            .await;
        for command in [
            SessionCommand::SetDownloadBuffer(16),
            SessionCommand::SetDiagnosticMode(true),
            SessionCommand::RunDiagnosticTest {
                path: "sample.bin".into(),
                connections: 1,
            },
        ] {
            f.session.apply(command).await;
            assert_eq!(f.session.snapshot().diagnostics.status.buffer_kib, 64);
            assert!(f.session.snapshot().diagnostics.status.running);
        }
        f.session.apply(SessionCommand::CancelInterrupt).await;
        assert!(f.session.snapshot().host.running);
        assert!(f.session.snapshot().diagnostics.status.running);
    }
    let before = f.session.snapshot();
    f.session
        .apply(SessionCommand::UpdatePermissions {
            expected_revision: before.policy.unwrap().revision,
            permissions: SharingPermissions::default(),
        })
        .await;
    assert!(f.session.snapshot().diagnostics.status.running);
    f.session
        .apply(SessionCommand::SetDiagnosticMode(false))
        .await;
    f.session.shutdown().await;
}

#[tokio::test]
async fn opaque_launch_handle_releases_permit_on_drop_and_legacy_api_still_runs() {
    let f = Fixture::new().await;
    // A separate real authority demonstrates the public handle independently
    // of HostSession and retains the existing async caller-owned API behavior.
    let host = HostController::new(f._temp.path().join("web"));
    host.select_root(f.root.clone()).await.unwrap();
    host.start(StartOptions::default()).await.unwrap();
    host.set_diagnostic_mode(true).await.unwrap();
    let task = host
        .begin_diagnostic_test("sample.bin".into(), 1)
        .await
        .unwrap();
    assert!(host.diagnostic_status().await.running);
    assert!(host
        .begin_diagnostic_test("sample.bin".into(), 1)
        .await
        .is_err());
    drop(task);
    let report = host
        .run_diagnostic_test("sample.bin".into(), 2)
        .await
        .unwrap();
    assert_eq!(report.bytes, 10003);
    let report = host
        .begin_diagnostic_test("sample.bin".into(), 4)
        .await
        .unwrap()
        .run()
        .await
        .unwrap();
    assert_eq!(report.bytes, 10003);
    host.stop().await.unwrap();
}

// A receiver installed after the result notification must be able to observe
// the already-owned outcome; later stale notifications cannot reintroduce it.
#[tokio::test]
async fn subscribing_after_completion_observes_owned_result_and_disable_clears_it() {
    let mut f = Fixture::new().await;
    f.start().await;
    let mut early = f.session.diagnostic_subscription();
    f.run().await;
    tokio::time::timeout(Duration::from_secs(2), early.changed())
        .await
        .unwrap()
        .unwrap();
    drop(early);
    let _late = f.session.diagnostic_subscription();
    f.session.observe().await;
    assert_eq!(
        f.session
            .snapshot()
            .diagnostics
            .status
            .result
            .unwrap()
            .bytes,
        10003
    );
    f.session
        .apply(SessionCommand::SetDiagnosticMode(false))
        .await;
    f.session.observe().await;
    let state = f.session.snapshot();
    assert!(!state.diagnostics.status.running);
    assert!(!state.diagnostics.status.enabled);
    assert!(state.diagnostics.status.result.is_none());
    assert!(state.diagnostics.problem.is_none());
    f.session.shutdown().await;
}

#[tokio::test]
async fn dropping_session_aborts_its_owned_probe_and_releases_listener() {
    let mut f = Fixture::new().await;
    f.start().await;
    f.run().await;
    let url = f.session.snapshot().host.manager_url.unwrap();
    let address = url.strip_prefix("http://").unwrap().to_owned();
    drop(f);
    // Windows may take over two seconds to report ConnectionRefused even for
    // an already closed loopback port; retain a bounded target-specific probe.
    let refusal_deadline = Duration::from_secs(if cfg!(windows) { 5 } else { 2 });
    tokio::time::timeout(refusal_deadline, async {
        loop {
            if tokio::net::TcpStream::connect(&address).await.is_err() {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("direct session drop left listener ownership behind");
}
