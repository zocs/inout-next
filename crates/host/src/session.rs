use crate::{
    DiagnosticReport, DiagnosticStatus, HostController, HostStatus, ShareEndpoint,
    SharingPermissions, StartFailure, StartOptions, StartReason,
};
use serde::Serialize;
use share_http::{PolicyStatus, TransferControl, TransferSnapshot};
use std::path::PathBuf;
use tokio::{
    sync::{oneshot, watch},
    task::JoinHandle,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Interrupt {
    Stop,
    Close,
}

pub enum SessionCommand {
    SelectRoot(PathBuf),
    Start(StartOptions),
    StartWithRoot {
        root: PathBuf,
        options: StartOptions,
    },
    StartWithPermissions {
        root: PathBuf,
        options: StartOptions,
        permissions: SharingPermissions,
    },
    StartWithFiles { files: Vec<PathBuf>, options: StartOptions },
    PublishSharedText { text: String, expected_revision: u64 },
    UpdatePermissions {
        expected_revision: u64,
        permissions: SharingPermissions,
    },
    RequestStop,
    RequestClose,
    CancelInterrupt,
    ConfirmInterrupt,
    SetDiagnosticMode(bool),
    SetDownloadBuffer(usize),
    ResetDiagnosticSettings,
    RunDiagnosticTest {
        path: String,
        connections: usize,
    },
    CancelDiagnosticTest,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProblemAction {
    SelectRoot,
    Start,
    Stop,
    Permissions,
}

/// The setting a problem points at, so each renderer can localize its advice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProblemReason {
    Folder,
    Resources,
    Key,
    PortInUse,
    Port,
    Policy,
    Other,
}

impl From<StartReason> for ProblemReason {
    fn from(reason: StartReason) -> Self {
        match reason {
            StartReason::NoFolder | StartReason::Folder => Self::Folder,
            StartReason::Resources => Self::Resources,
            StartReason::Key => Self::Key,
            StartReason::PortInUse => Self::PortInUse,
            StartReason::Port => Self::Port,
            StartReason::AlreadyRunning | StartReason::Other => Self::Other,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SessionDiagnostics {
    pub status: DiagnosticStatus,
    pub problem: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct SessionProblem {
    pub action: ProblemAction,
    pub reason: ProblemReason,
    pub detail: String,
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSnapshot {
    pub host: HostStatus,
    /// Actual flags and revision of the current service; credentials stay private.
    pub policy: Option<PolicyStatus>,
    /// Labelled share addresses in recommended order; empty while stopped.
    pub endpoints: Vec<ShareEndpoint>,
    pub transfers: TransferSnapshot,
    /// Bounded host-only HTTP observations; never exposed by a guest API.
    pub access: Vec<share_http::AccessRecord>,
    pub shared_text: Option<share_http::SharedText>,
    pub tools_problem: Option<String>,
    pub confirmation: Option<Interrupt>,
    pub exit_ready: bool,
    pub problem: Option<SessionProblem>,
    pub diagnostics: SessionDiagnostics,
}

/// Renderer-independent application ownership and interruption confirmation.
/// Keep this owner outside view construction so replacing a surface cannot
/// drop an admitted transfer. Receipts cover the current service generation.
pub struct HostSession {
    host: HostController,
    state: SessionSnapshot,
    transfers: Option<TransferControl>,
    diagnostic_task: Option<OwnedDiagnostic>,
    diagnostic_changes: watch::Sender<()>,
}

struct OwnedDiagnostic {
    task: JoinHandle<()>,
    outcome: oneshot::Receiver<Result<DiagnosticReport, String>>,
}

impl Drop for OwnedDiagnostic {
    fn drop(&mut self) {
        // Async cleanup joins normally. Direct owner drop must still cancel
        // its task rather than detach its sockets into the runtime.
        self.task.abort();
    }
}

impl HostSession {
    pub fn new(host: HostController) -> Self {
        let capabilities = host.capabilities();
        Self {
            host,
            transfers: None,
            diagnostic_task: None,
            diagnostic_changes: watch::channel(()).0,
            state: SessionSnapshot {
                host: HostStatus {
                    root: None,
                    running: false,
                    manager_url: None,
                    addresses: Vec::new(),
                    active_settings: None,
                    capabilities,
                    selected_files: Vec::new(),
                },
                policy: None,
                endpoints: Vec::new(),
                transfers: TransferSnapshot::default(),
                access: Vec::new(),
                shared_text: None,
                tools_problem: None,
                confirmation: None,
                exit_ready: false,
                problem: None,
                diagnostics: SessionDiagnostics::default(),
            },
        }
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        self.state.clone()
    }

    pub fn transfer_subscription(&self) -> Option<watch::Receiver<()>> {
        self.transfers.as_ref().map(TransferControl::subscribe)
    }

    pub fn diagnostic_subscription(&self) -> watch::Receiver<()> {
        self.diagnostic_changes.subscribe()
    }

    pub async fn observe(&mut self) {
        let was_running = self.state.host.running;
        self.observe_diagnostic_completion().await;
        self.state.host = self.host.status().await;
        self.state.policy = self.host.policy_status().await;
        self.state.endpoints = self.host.endpoints().await;
        self.state.access = self.host.activity().await.0;
        self.state.shared_text = self.host.shared_text().await.ok();
        if !self.state.host.running { self.state.tools_problem = None; }
        if self.state.host.running && self.transfers.is_none() {
            self.transfers = self.host.transfer_control().await;
        }
        self.state.transfers = self
            .transfers
            .as_ref()
            .map(TransferControl::snapshot)
            .unwrap_or_default();
        if was_running && !self.state.host.running {
            self.join_diagnostic().await;
            self.state.diagnostics.problem = None;
        }
        self.state.diagnostics.status = self.host.diagnostic_status().await;
        // A completed client may release its permit just before sending the
        // outcome. Keep the session busy until that outcome has been consumed.
        self.state.diagnostics.status.running |= self.diagnostic_task.is_some();
    }

    pub async fn apply(&mut self, command: SessionCommand) {
        if self.state.exit_ready {
            return;
        }
        // A queued policy edit cannot change even the view snapshot while an
        // interruption is awaiting confirmation.
        if self.state.confirmation.is_some()
            && matches!(command, SessionCommand::UpdatePermissions { .. } | SessionCommand::PublishSharedText { .. })
        {
            return;
        }
        // An existing running controller may be moved into this owner. Never
        // decide interruption from the constructor's provisional empty state.
        self.observe().await;
        if self.state.confirmation.is_some()
            && matches!(
                command,
                SessionCommand::SetDiagnosticMode(true)
                    | SessionCommand::SetDownloadBuffer(_)
                    | SessionCommand::ResetDiagnosticSettings
                    | SessionCommand::RunDiagnosticTest { .. }
            )
        {
            self.state.diagnostics.problem =
                Some("Resolve the pending interruption before changing local diagnostics".into());
            return;
        }
        if self.state.confirmation.is_some()
            && matches!(
                command,
                SessionCommand::SelectRoot(_)
                    | SessionCommand::Start(_)
                    | SessionCommand::StartWithRoot { .. }
                    | SessionCommand::StartWithPermissions { .. }
                    | SessionCommand::StartWithFiles { .. }
            )
        {
            return;
        }
        let folder = |detail: String| SessionProblem {
            action: ProblemAction::SelectRoot,
            reason: ProblemReason::Folder,
            detail,
        };
        let problem = match command {
            SessionCommand::PublishSharedText { text, expected_revision } => {
                self.state.tools_problem = self.host.publish_text(text, expected_revision).await.err();
                None
            }
            SessionCommand::SelectRoot(root) => {
                Some(self.host.select_root(root).await.err().map(folder))
            }
            SessionCommand::Start(options) => Some(self.start(options).await.err()),
            SessionCommand::StartWithFiles { files, options } => {
                match self.host.select_files(files).await {
                    Ok(_) => Some(self.start_with_permissions(options, SharingPermissions::default()).await.err()),
                    Err(detail) => Some(Some(folder(detail))),
                }
            }
            SessionCommand::StartWithRoot { root, options } => {
                match self.host.select_root(root).await {
                    Ok(_) => Some(self.start(options).await.err()),
                    Err(detail) => Some(Some(folder(detail))),
                }
            }
            SessionCommand::StartWithPermissions {
                root,
                options,
                permissions,
            } => match self.host.select_root(root).await {
                Ok(_) => Some(
                    self.start_with_permissions(options, permissions)
                        .await
                        .err(),
                ),
                Err(detail) => Some(Some(folder(detail))),
            },
            SessionCommand::UpdatePermissions {
                expected_revision,
                permissions,
            } => match self
                .host
                .update_permissions(expected_revision, permissions)
                .await
            {
                Ok(_) => {
                    if self
                        .state
                        .problem
                        .as_ref()
                        .is_some_and(|problem| problem.action == ProblemAction::Permissions)
                    {
                        self.state.problem = None;
                    }
                    None
                }
                Err(detail) => Some(Some(SessionProblem {
                    action: ProblemAction::Permissions,
                    reason: ProblemReason::Policy,
                    detail,
                })),
            },
            SessionCommand::RequestStop => {
                if self.state.host.running && self.state.confirmation != Some(Interrupt::Close) {
                    self.state.confirmation = Some(Interrupt::Stop);
                    self.state.problem = None;
                }
                None
            }
            SessionCommand::RequestClose => {
                self.state.problem = None;
                if self.state.host.running {
                    self.state.confirmation = Some(Interrupt::Close);
                } else {
                    self.state.exit_ready = true;
                }
                None
            }
            SessionCommand::CancelInterrupt => {
                self.state.confirmation = None;
                None
            }
            SessionCommand::ConfirmInterrupt => {
                if let Some(interrupt) = self.state.confirmation.take() {
                    self.disable_diagnostics().await;
                    let result = self.host.stop().await;
                    self.state.exit_ready = result.is_ok() && interrupt == Interrupt::Close;
                    Some(result.err().map(stop_problem))
                } else {
                    None
                }
            }
            SessionCommand::SetDiagnosticMode(enabled) => {
                if enabled {
                    self.state.diagnostics.problem =
                        self.host.set_diagnostic_mode(true).await.err();
                } else {
                    self.disable_diagnostics().await;
                }
                None
            }
            SessionCommand::SetDownloadBuffer(kib) => {
                self.state.diagnostics.problem = if self.diagnostic_task.is_some() {
                    Some("Wait for the test or cancel it before changing settings".into())
                } else {
                    self.host.set_download_buffer(kib).await.err()
                };
                None
            }
            SessionCommand::ResetDiagnosticSettings => {
                self.state.diagnostics.problem = if self.diagnostic_task.is_some() {
                    Some("Wait for the test or cancel it before changing settings".into())
                } else {
                    self.host.reset_diagnostic_settings().await.err()
                };
                None
            }
            SessionCommand::RunDiagnosticTest { path, connections } => {
                self.state.diagnostics.problem = if self.diagnostic_task.is_some() {
                    Some("A local test is already running".into())
                } else {
                    match self.host.begin_diagnostic_test(path, connections).await {
                        Ok(probe) => {
                            let (sender, outcome) = oneshot::channel();
                            let changes = self.diagnostic_changes.clone();
                            let task = tokio::spawn(async move {
                                let result = probe.run().await;
                                // Publish before waking: observation can receive and
                                // join even if this task has not exited yet.
                                let _ = sender.send(result);
                                changes.send_replace(());
                            });
                            self.diagnostic_task = Some(OwnedDiagnostic { task, outcome });
                            None
                        }
                        Err(problem) => Some(problem),
                    }
                };
                None
            }
            SessionCommand::CancelDiagnosticTest => {
                let active = self.diagnostic_task.is_some();
                let error = self.host.cancel_diagnostic_test().await.err();
                self.join_diagnostic().await;
                self.state.diagnostics.problem =
                    error.or_else(|| active.then(|| "Local test canceled".into()));
                None
            }
        };
        if let Some(problem) = problem {
            self.state.problem = problem;
        }
        self.observe().await;
    }

    async fn start(&mut self, options: StartOptions) -> Result<HostStatus, SessionProblem> {
        let result = self.host.start_checked(options).await;
        self.started(result).await
    }

    async fn start_with_permissions(
        &mut self,
        options: StartOptions,
        permissions: SharingPermissions,
    ) -> Result<HostStatus, SessionProblem> {
        let result = self
            .host
            .start_with_permissions_checked(options, permissions)
            .await;
        self.started(result).await
    }

    async fn started(
        &mut self,
        result: Result<HostStatus, StartFailure>,
    ) -> Result<HostStatus, SessionProblem> {
        if result.is_ok() {
            self.transfers = self.host.transfer_control().await;
        }
        result.map_err(|StartFailure { reason, message }| SessionProblem {
            action: ProblemAction::Start,
            reason: reason.into(),
            detail: message.to_owned(),
        })
    }

    pub async fn shutdown(&mut self) {
        self.disable_diagnostics().await;
        self.state.problem = self.host.stop().await.err().map(stop_problem);
        self.state.confirmation = None;
        self.state.exit_ready = true;
        self.observe().await;
    }

    async fn disable_diagnostics(&mut self) {
        let error = self.host.set_diagnostic_mode(false).await.err();
        self.join_diagnostic().await;
        self.state.diagnostics.problem = error;
    }

    async fn join_diagnostic(&mut self) {
        if let Some(mut owned) = self.diagnostic_task.take() {
            let _ = (&mut owned.outcome).await;
            let _ = (&mut owned.task).await;
        }
    }

    async fn observe_diagnostic_completion(&mut self) {
        let result = match self
            .diagnostic_task
            .as_mut()
            .map(|owned| owned.outcome.try_recv())
        {
            Some(Ok(result)) => Some(result),
            Some(Err(oneshot::error::TryRecvError::Closed)) => {
                Some(Err("The local test could not complete".into()))
            }
            _ => None,
        };
        if let Some(result) = result {
            let mut owned = self
                .diagnostic_task
                .take()
                .expect("observed diagnostic owner");
            self.state.diagnostics.problem = if (&mut owned.task).await.is_ok() {
                result.err()
            } else {
                Some("The local test could not complete".into())
            };
        }
    }
}

fn stop_problem(detail: String) -> SessionProblem {
    SessionProblem {
        action: ProblemAction::Stop,
        reason: ProblemReason::Other,
        detail,
    }
}

#[cfg(test)]
mod diagnostic_pending_tests {
    use super::*;
    use crate::diagnostics::Diagnostics;
    use share_http::DownloadControl;
    use std::{net::Ipv4Addr, time::Duration};
    use tokio::io::AsyncReadExt;

    struct HeldPeer {
        task: JoinHandle<usize>,
        closed: oneshot::Receiver<()>,
    }

    impl HeldPeer {
        fn assert_open(&mut self) {
            assert!(
                matches!(
                    self.closed.try_recv(),
                    Err(oneshot::error::TryRecvError::Empty)
                ),
                "held diagnostic socket ended before cleanup"
            );
        }

        async fn assert_drained(mut self) {
            tokio::time::timeout(Duration::from_secs(2), &mut self.closed)
                .await
                .expect("cleanup did not close the held diagnostic socket")
                .unwrap();
            assert_eq!(
                tokio::time::timeout(Duration::from_secs(2), self.task)
                    .await
                    .unwrap()
                    .unwrap(),
                0,
                "diagnostic driver survived joined cleanup"
            );
        }
    }

    struct Fixture {
        session: HostSession,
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
                "<!doctype html><title>Held peer</title>",
            )
            .unwrap();
            std::fs::write(root.join("sample.bin"), vec![21; 10003]).unwrap();
            let host = HostController::new(web).with_live_permissions();
            host.select_root(root).await.unwrap();
            host.start(StartOptions::default()).await.unwrap();
            Self {
                session: HostSession::new(host),
                _temp: temp,
            }
        }

        async fn hold_probe(&mut self) -> HeldPeer {
            // Only the HTTP peer is controlled. The actual service remains
            // running for lifecycle/policy commands. This private composition
            // redirects its diagnostic authority to a peer that withholds HEAD
            // response bytes; no production hook or storage provider is added.
            let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
                .await
                .unwrap();
            let port = listener.local_addr().unwrap().port();
            let (entered, entry) = oneshot::channel();
            let (closed, closure) = oneshot::channel();
            let task = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut headers = Vec::new();
                while !headers.ends_with(b"\r\n\r\n") {
                    headers.push(socket.read_u8().await.unwrap());
                }
                assert!(headers.starts_with(b"HEAD "));
                entered.send(()).unwrap();
                // The absent response is the explicit completion gate. EOF is
                // observable only after the owner drops its real client/driver.
                let count = socket.read(&mut [0]).await.unwrap();
                let _ = closed.send(());
                count
            });
            self.session.host.state.lock().await.diagnostics = Some(Diagnostics::new(
                port,
                None,
                DownloadControl::default(),
                self.session.host.probe_permit.clone(),
            ));
            self.apply(SessionCommand::SetDiagnosticMode(true)).await;
            self.apply(SessionCommand::SetDownloadBuffer(64)).await;
            self.apply(SessionCommand::RunDiagnosticTest {
                path: "sample.bin".into(),
                connections: 4,
            })
            .await;
            tokio::time::timeout(Duration::from_secs(2), entry)
                .await
                .expect("real diagnostic client did not enter the held HEAD")
                .unwrap();
            self.session.observe().await;
            assert!(self.session.snapshot().diagnostics.status.running);
            HeldPeer {
                task,
                closed: closure,
            }
        }

        async fn apply(&mut self, command: SessionCommand) {
            tokio::time::timeout(Duration::from_secs(2), self.session.apply(command))
                .await
                .expect("short session command waited behind the held diagnostic client");
        }
    }

    #[tokio::test]
    async fn held_network_probe_rejects_busy_commands_and_survives_policy_and_canceled_interruptions(
    ) {
        let mut f = Fixture::new().await;
        let mut peer = f.hold_probe().await;
        let original = f.session.snapshot();
        for command in [
            SessionCommand::RunDiagnosticTest {
                path: "sample.bin".into(),
                connections: 1,
            },
            SessionCommand::SetDownloadBuffer(16),
            SessionCommand::ResetDiagnosticSettings,
        ] {
            f.apply(command).await;
            let state = f.session.snapshot();
            assert!(state.diagnostics.problem.is_some());
            assert!(state.diagnostics.status.running);
            assert_eq!(state.diagnostics.status.buffer_kib, 64);
            peer.assert_open();
        }
        f.apply(SessionCommand::UpdatePermissions {
            expected_revision: original.policy.as_ref().unwrap().revision,
            permissions: SharingPermissions {
                upload: true,
                ..Default::default()
            },
        })
        .await;
        let changed = f.session.snapshot();
        assert_eq!(
            changed.policy.as_ref().unwrap().revision,
            original.policy.unwrap().revision + 1
        );
        assert_eq!(changed.host.manager_url, original.host.manager_url);
        assert!(changed.diagnostics.status.running);
        peer.assert_open();
        for interrupt in [Interrupt::Stop, Interrupt::Close] {
            f.apply(if interrupt == Interrupt::Stop {
                SessionCommand::RequestStop
            } else {
                SessionCommand::RequestClose
            })
            .await;
            assert_eq!(f.session.snapshot().confirmation, Some(interrupt));
            f.apply(SessionCommand::SetDownloadBuffer(16)).await;
            assert_eq!(f.session.snapshot().diagnostics.status.buffer_kib, 64);
            f.apply(SessionCommand::CancelInterrupt).await;
            assert!(f.session.snapshot().host.running);
            assert!(f.session.snapshot().diagnostics.status.running);
            peer.assert_open();
        }
        f.apply(SessionCommand::CancelDiagnosticTest).await;
        assert!(f.session.diagnostic_task.is_none());
        assert!(!f.session.snapshot().diagnostics.status.running);
        assert!(f.session.snapshot().host.running);
        peer.assert_drained().await;
        f.session.shutdown().await;
    }

    #[tokio::test]
    async fn held_network_probe_cleanup_joins_socket_and_cannot_publish_into_restart() {
        for action in ["cancel", "disable", "stop", "close", "shutdown"] {
            let mut f = Fixture::new().await;
            let mut changes = f.session.diagnostic_subscription();
            let mut peer = f.hold_probe().await;
            peer.assert_open();
            assert!(f.session.snapshot().diagnostics.status.running, "{action}");
            match action {
                "cancel" => f.apply(SessionCommand::CancelDiagnosticTest).await,
                "disable" => f.apply(SessionCommand::SetDiagnosticMode(false)).await,
                "stop" | "close" => {
                    f.apply(if action == "stop" {
                        SessionCommand::RequestStop
                    } else {
                        SessionCommand::RequestClose
                    })
                    .await;
                    peer.assert_open();
                    assert!(f.session.snapshot().diagnostics.status.running);
                    f.apply(SessionCommand::ConfirmInterrupt).await;
                }
                "shutdown" => tokio::time::timeout(Duration::from_secs(2), f.session.shutdown())
                    .await
                    .unwrap(),
                _ => unreachable!(),
            }
            assert!(f.session.diagnostic_task.is_none(), "{action}");
            let state = f.session.snapshot();
            assert!(!state.diagnostics.status.running, "{action}");
            assert!(state.diagnostics.status.result.is_none(), "{action}");
            peer.assert_drained().await;
            tokio::time::timeout(Duration::from_secs(2), changes.changed())
                .await
                .unwrap()
                .unwrap();
            f.session.observe().await;
            assert!(f.session.snapshot().diagnostics.status.result.is_none());
            if action == "stop" {
                // Restart uses a fresh Diagnostics for the real FsStore service,
                // independently of the old controlled peer and its notification.
                f.apply(SessionCommand::Start(StartOptions::default()))
                    .await;
                f.apply(SessionCommand::SetDiagnosticMode(true)).await;
                assert!(f.session.snapshot().diagnostics.status.result.is_none());
                f.apply(SessionCommand::RunDiagnosticTest {
                    path: "sample.bin".into(),
                    connections: 2,
                })
                .await;
                tokio::time::timeout(Duration::from_secs(2), changes.changed())
                    .await
                    .unwrap()
                    .unwrap();
                f.session.observe().await;
                let report = f.session.snapshot().diagnostics.status.result.unwrap();
                assert_eq!(
                    (report.bytes, report.connections, report.buffer_kib),
                    (10003, 2, 128)
                );
            }
            f.session.shutdown().await;
        }
    }
}
