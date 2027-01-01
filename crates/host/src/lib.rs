mod capabilities;
mod native_selection;
mod network;
mod permissions;
mod session;
pub use native_selection::{native_selection_page, NativeSelectionEntry, NativeSelectionPage};
pub use network::{LinkKind, ShareEndpoint};
pub use permissions::SharingPermissions;
pub use session::{
    HostSession, Interrupt, ProblemAction, ProblemReason, SessionCommand, SessionDiagnostics,
    SessionProblem, SessionSnapshot,
};
#[path = "diagnostics.rs"]
pub(crate) mod diagnostics;
pub use capabilities::{HostCapabilities, StorageKind};
use diagnostics::Diagnostics;
pub use diagnostics::{DiagnosticReport, DiagnosticStatus, DiagnosticTask};
use serde::{Deserialize, Serialize};
pub use share_http::PolicyStatus;
use share_http::{KeyUpdate, PolicyUpdate, RunningServer, ServerConfig, ServerError, WebBundle};
use std::sync::Arc;
use std::{
    net::{Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
};
use tokio::sync::{Mutex, Semaphore};

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartOptions {
    pub network: bool,
    pub port: u16,
    pub uploads: bool,
    pub manage: bool,
    pub key: Option<String>,
    #[serde(default)]
    pub tools: bool,
    #[serde(default)]
    pub tools_port: Option<u16>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSettings {
    pub network: bool,
    pub port: u16,
    pub uploads: bool,
    pub manage: bool,
    pub auth_required: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub tools: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools_port: Option<u16>,
}
fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostStatus {
    pub root: Option<String>,
    pub running: bool,
    pub manager_url: Option<String>,
    pub addresses: Vec<String>,
    pub active_settings: Option<ActiveSettings>,
    pub capabilities: HostCapabilities,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub selected_files: Vec<String>,
}

/// Which setting a failed start points at, for hosts that localize messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StartReason {
    AlreadyRunning,
    NoFolder,
    Folder,
    Resources,
    Key,
    PortInUse,
    Port,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartFailure {
    pub reason: StartReason,
    pub message: &'static str,
}

impl StartFailure {
    fn new(reason: StartReason) -> Self {
        let message = match reason {
            StartReason::AlreadyRunning => "The service is already running",
            StartReason::NoFolder => "Choose a folder before starting the service",
            StartReason::Folder => "The selected folder is no longer available; choose another folder",
            StartReason::Resources => {
                "The web resources are missing or inside the shared folder; choose a folder that does not contain the application"
            }
            StartReason::Key => "The access key must not be blank",
            StartReason::PortInUse => {
                "The port is already in use; choose another port or use 0"
            }
            StartReason::Port => "The port is not available; choose another port or use 0",
            StartReason::Other => {
                "The service could not start; check the folder, assets and port"
            }
        };
        Self { reason, message }
    }
}

enum WebSource {
    Directory(PathBuf),
    Bundle(WebBundle),
}

#[derive(Default)]
struct HostState {
    root: Option<PathBuf>,
    running: Option<RunningServer>,
    endpoints: Vec<ShareEndpoint>,
    addresses: Vec<String>,
    active_settings: Option<ActiveSettings>,
    diagnostics: Option<Arc<Diagnostics>>,
    access: share_http::AccessControl,
    transfers: share_http::TransferControl,
    selected_files: Option<Arc<share_storage::SelectedFilesStore>>,
    tools: Option<share_http::ToolsControl>,
    tools_running: Option<RunningServer>,
}

impl HostState {
    fn status(&self, capabilities: HostCapabilities) -> HostStatus {
        HostStatus {
            root: self
                .root
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned()),
            running: self.running.is_some(),
            manager_url: self
                .running
                .as_ref()
                .map(|server| format!("http://127.0.0.1:{}", server.address().port())),
            addresses: self.addresses.clone(),
            active_settings: self.active_settings.clone(),
            capabilities,
            selected_files: self
                .selected_files
                .as_ref()
                .map(|store| store.names())
                .unwrap_or_default(),
        }
    }
}

/// Owns the service lifecycle. Serializing transitions prevents two starts or a
/// root change from racing a listener that is still starting or shutting down.
pub struct HostController {
    web: WebSource,
    capabilities: HostCapabilities,
    live_permissions: bool,
    state: Mutex<HostState>,
    probe_permit: Arc<Semaphore>,
    preference: Option<Arc<share_storage::FolderPreference>>,
}

impl HostController {
    pub fn new_android_private(web_dir: PathBuf, root: PathBuf) -> Result<Self, String> {
        use share_storage::FileStore;
        let mut host = Self::new_app_private(web_dir.clone(), root.clone())?;
        // Validate against the private root before any external folder choice.
        // The immutable pages then remain independent of Android's FUSE root.
        let assets = share_storage::FsStore::new(root)
            .and_then(|store| store.web_assets(&web_dir))
            .map_err(|_| "The packaged web assets are missing or incomplete")?;
        host.web = WebSource::Bundle(
            WebBundle::from_snapshot(assets)
                .map_err(|_| "The packaged web assets are missing or incomplete")?,
        );
        host.capabilities.foreground_only = false;
        host.capabilities.background_sharing = true;
        host.capabilities.choose_folder = true;
        host.capabilities.storage_kind = StorageKind::Folder;
        Ok(host)
    }
    pub fn new(web_dir: PathBuf) -> Self {
        Self::with_source(WebSource::Directory(web_dir))
    }

    /// Serve pages compiled into the host. No resource directory is read, so
    /// the shared folder may contain the application itself.
    pub fn new_embedded(bundle: WebBundle) -> Self {
        Self::with_source(WebSource::Bundle(bundle))
    }

    /// A private-storage mobile host with immutable compiled resources. No
    /// ambient bundle directory or sandbox ancestor needs to be enumerated.
    pub fn new_app_private_embedded(bundle: WebBundle, root: PathBuf) -> Result<Self, String> {
        let root = checked_root(root)?;
        let mut host = Self::new_embedded(bundle);
        host.capabilities = HostCapabilities::app_private();
        host.state.get_mut().root = Some(root);
        Ok(host)
    }

    fn with_source(web: WebSource) -> Self {
        Self {
            web,
            capabilities: HostCapabilities::default(),
            live_permissions: false,
            state: Mutex::new(HostState::default()),
            probe_permit: Arc::new(Semaphore::new(1)),
            preference: None,
        }
    }

    pub fn new_app_private(web_dir: PathBuf, root: PathBuf) -> Result<Self, String> {
        let root = checked_root(root)?;
        let web_dir = web_dir
            .canonicalize()
            .map_err(|_| "The packaged web resources are unavailable")?;
        if !checked_assets(&web_dir) {
            return Err("The packaged web assets are missing or incomplete".into());
        }
        if root.starts_with(&web_dir) || web_dir.starts_with(&root) {
            return Err("App storage must be separate from the application resources".into());
        }
        Ok(Self {
            web: WebSource::Directory(web_dir),
            capabilities: HostCapabilities::app_private(),
            live_permissions: false,
            state: Mutex::new(HostState {
                root: Some(root),
                ..HostState::default()
            }),
            probe_permit: Arc::new(Semaphore::new(1)),
            preference: None,
        })
    }

    pub fn capabilities(&self) -> HostCapabilities {
        self.capabilities
    }

    pub fn with_folder_preference(mut self, directory: PathBuf) -> Self {
        let preference = Arc::new(share_storage::FolderPreference::new(directory));
        if let Some(root) = preference.load() {
            self.state.get_mut().root = Some(root);
        }
        self.preference = Some(preference);
        self
    }

    /// First launch selects the system Downloads directory without starting a listener.
    /// An explicit remembered selection always wins, including one now unavailable.
    pub fn with_initial_download(mut self) -> Self {
        if self.capabilities.choose_folder
            && self
                .preference
                .as_ref()
                .and_then(|preference| preference.load())
                .is_none()
        {
            if let Some(folder) = share_storage::common_folders()
                .into_iter()
                .find(|folder| folder.id == "downloads")
            {
                self.state.get_mut().root = Some(folder.path);
            }
        }
        self
    }

    pub async fn activity(&self) -> (Vec<share_http::AccessRecord>, share_http::TransferSnapshot) {
        let state = self.state.lock().await;
        (state.access.snapshot(), state.transfers.snapshot())
    }

    /// Make upload and management modules available for this host's listeners.
    /// Availability does not grant permission: each start and subsequent update
    /// still supplies the independent admission flags.
    pub fn with_live_permissions(mut self) -> Self {
        self.live_permissions = true;
        self
    }

    pub async fn use_initial_download(&self, root: PathBuf) -> Result<HostStatus, String> {
        let preference = self.preference.clone();
        let remembered = tokio::task::spawn_blocking(move || preference.and_then(|p| p.load()))
            .await
            .map_err(|_| "The folder preference could not be read")?;
        if remembered.is_some() {
            return Ok(self.status().await);
        }
        self.select_root(root).await
    }

    pub async fn shared_text(&self) -> Result<share_http::SharedText, String> {
        self.state
            .lock()
            .await
            .tools
            .as_ref()
            .map(|tools| tools.snapshot())
            .ok_or("Enable tools before starting sharing".into())
    }
    pub async fn publish_text(
        &self,
        text: String,
        expected_revision: u64,
    ) -> Result<share_http::SharedText, String> {
        self.state
            .lock()
            .await
            .tools
            .as_ref()
            .ok_or("Enable tools before starting sharing")?
            .publish(text, expected_revision)
            .map_err(|error| {
                match error {
                    share_domain::Error::TooLarge => "Shared text exceeds 32 KiB",
                    _ => "Shared text changed; refresh and try again",
                }
                .into()
            })
    }

    pub async fn select_root(&self, root: PathBuf) -> Result<HostStatus, String> {
        if !self.capabilities.choose_folder {
            return Err("This preview shares only its own app storage".into());
        }
        let mut state = self.state.lock().await;
        if state.running.is_some() {
            return Err("Stop the service before choosing another folder".into());
        }
        let root = tokio::task::spawn_blocking(move || checked_root(root))
            .await
            .map_err(|_| "The folder validation could not complete")??;
        if let Some(preference) = self.preference.clone() {
            let selected = root.clone();
            tokio::task::spawn_blocking(move || preference.save(&selected))
                .await
                .map_err(|_| "The folder preference could not be saved")?
                .map_err(|_| "The folder preference could not be saved")?;
        }
        state.root = Some(root);
        state.selected_files = None;
        Ok(state.status(self.capabilities))
    }

    pub async fn select_files(&self, files: Vec<PathBuf>) -> Result<HostStatus, String> {
        if !self.capabilities.open_manager || !self.capabilities.choose_folder {
            return Err("Selecting files is unavailable".into());
        }
        let mut state = self.state.lock().await;
        if state.running.is_some() {
            return Err("Stop the service before choosing another folder".into());
        }
        let root = files
            .first()
            .and_then(|file| file.parent())
            .map(Path::to_path_buf)
            .ok_or("Choose files to share")?;
        let store =
            tokio::task::spawn_blocking(move || share_storage::SelectedFilesStore::new(&files))
                .await
                .map_err(|_| "The selected files are unavailable")?
                .map_err(|_| "Choose readable files with distinct names")?;
        state.root = Some(root);
        state.selected_files = Some(Arc::new(store));
        Ok(state.status(self.capabilities))
    }

    pub async fn start(&self, options: StartOptions) -> Result<HostStatus, String> {
        let permissions = SharingPermissions {
            upload: options.uploads,
            manage: options.manage,
            rename: options.manage,
            delete: options.manage && options.key.is_some(),
        };
        self.start_with_permissions_mode(options, permissions, true)
            .await
            .map_err(|failure| failure.message.to_owned())
    }

    /// Start, reporting which setting a failure points at.
    pub async fn start_checked(&self, options: StartOptions) -> Result<HostStatus, StartFailure> {
        let permissions = SharingPermissions {
            upload: options.uploads,
            manage: options.manage,
            rename: options.manage,
            delete: options.manage && options.key.is_some(),
        };
        self.start_with_permissions_checked(options, permissions)
            .await
    }

    /// Start with independent permissions. Explicit deletion without a key is
    /// rejected; module availability is fixed for the lifetime of the listener.
    pub async fn start_with_permissions_checked(
        &self,
        options: StartOptions,
        permissions: SharingPermissions,
    ) -> Result<HostStatus, StartFailure> {
        self.start_with_permissions_mode(options, permissions, false)
            .await
    }

    async fn start_with_permissions_mode(
        &self,
        options: StartOptions,
        mut permissions: SharingPermissions,
        port_fallback: bool,
    ) -> Result<HostStatus, StartFailure> {
        let mut state = self.state.lock().await;
        if state.running.is_some() {
            return Err(StartFailure::new(StartReason::AlreadyRunning));
        }
        let root = state
            .root
            .clone()
            .ok_or(StartFailure::new(StartReason::NoFolder))?;
        let selected_files = state.selected_files.clone();
        if selected_files.is_some() {
            permissions = SharingPermissions::default();
        }
        if permissions.delete && options.key.is_none() {
            return Err(StartFailure {
                reason: StartReason::Key,
                message: "Set an access key before enabling deletion",
            });
        }
        let listen = SocketAddr::from((
            if options.network {
                Ipv4Addr::UNSPECIFIED
            } else {
                Ipv4Addr::LOCALHOST
            },
            options.port,
        ));
        let mut config = ServerConfig::new(root.clone(), listen);
        match &self.web {
            WebSource::Directory(path) => config.web_dir = Some(path.clone()),
            WebSource::Bundle(bundle) => config.web_bundle = Some(bundle.clone()),
        }
        let auth_required = options.key.is_some();
        let diagnostic_key = options.key.clone();
        config.key = options.key;
        config.writable = options.uploads || options.manage;
        config.permissions = Some(permissions.into());
        config.modules = vec!["files".into()];
        if options.tools {
            config.modules.push("tools".into());
        }
        let tools = options.tools.then(|| config.tools_control.clone());
        // A fresh listener owns fresh history; retained handles keep the last session
        // visible after Stop, without maintaining log files or per-chunk messages.
        let access = config.access_control.clone();
        let transfers = config.transfer_control.clone();
        if selected_files.is_none() && (self.live_permissions || options.uploads) {
            config.modules.push("uploads".into());
        }
        if selected_files.is_none() && (self.live_permissions || options.manage) {
            config.modules.push("manage".into());
        }
        if config.key.as_ref().is_some_and(|key| key.trim().is_empty()) {
            return Err(StartFailure::new(StartReason::Key));
        }
        let store: Arc<dyn share_storage::FileStore> = match selected_files {
            Some(store) => store,
            None => Arc::new(
                tokio::task::spawn_blocking(move || share_storage::FsStore::new(root))
                    .await
                    .map_err(|_| StartFailure::new(StartReason::Folder))?
                    .map_err(|_| StartFailure::new(StartReason::Folder))?,
            ),
        };
        if let Some(web) = config.web_dir.take() {
            let provider = store.clone();
            config.web_bundle = Some(
                tokio::task::spawn_blocking(move || {
                    share_http::WebBundle::from_snapshot(provider.web_assets(&web)?)
                })
                .await
                .map_err(|_| StartFailure::new(StartReason::Resources))?
                .map_err(|_| StartFailure::new(StartReason::Resources))?,
            );
        }
        let mut tools_config = config.clone();
        let result = if port_fallback {
            share_http::start_with_store_with_port_fallback(config, store.clone()).await
        } else {
            share_http::start_with_store(config, store.clone()).await
        };
        let running = result.map_err(|error| {
            StartFailure::new(match error {
                ServerError::Policy => StartReason::Key,
                ServerError::Root(_) => StartReason::Folder,
                ServerError::Assets(_) => StartReason::Resources,
                ServerError::Io(error) => match error.kind() {
                    std::io::ErrorKind::AddrInUse => StartReason::PortInUse,
                    std::io::ErrorKind::AddrNotAvailable | std::io::ErrorKind::PermissionDenied => {
                        StartReason::Port
                    }
                    _ => StartReason::Other,
                },
                _ => StartReason::Other,
            })
        })?;
        let tools_running = if options.tools {
            tools_config.listen.set_port(
                options
                    .tools_port
                    .unwrap_or_else(|| share_domain::ServiceDefaults::default().tools_port),
            );
            tools_config.modules = vec!["tools".into()];
            tools_config.permissions = Some(share_domain::Permissions::default());
            tools_config.writable = false;
            tools_config.authentication = Some(running.policy_control());
            match share_http::start_with_store_with_port_fallback(tools_config, store).await {
                Ok(server) => Some(server),
                Err(_) => {
                    let _ = running.stop().await;
                    return Err(StartFailure {
                        reason: StartReason::Port,
                        message:
                            "The tools port is unavailable; choose another tools port or use 0",
                    });
                }
            }
        } else {
            None
        };
        let tools_port = tools_running.as_ref().map(|server| server.address().port());
        let port = running.address().port();
        state.endpoints = network::endpoints(port, options.network);
        state.addresses = state
            .endpoints
            .iter()
            .filter(|endpoint| endpoint.kind != LinkKind::Loopback)
            .map(|endpoint| endpoint.url.clone())
            .collect();
        state.active_settings = Some(ActiveSettings {
            network: options.network,
            port,
            uploads: permissions.upload,
            manage: permissions.manage,
            auth_required,
            tools: options.tools,
            tools_port,
        });
        state.diagnostics = Some(Diagnostics::new(
            port,
            diagnostic_key,
            running.download_control(),
            self.probe_permit.clone(),
        ));
        state.running = Some(running);
        state.access = access;
        state.transfers = transfers;
        state.tools = tools;
        state.tools_running = tools_running;
        Ok(state.status(self.capabilities))
    }

    pub async fn policy_status(&self) -> Option<PolicyStatus> {
        self.state
            .lock()
            .await
            .running
            .as_ref()
            .map(|running| running.policy_control().status())
    }

    /// Publish a revision-checked admission policy without replacing the key,
    /// listener, diagnostics, endpoints, or transfer observation owner.
    pub async fn update_permissions(
        &self,
        expected_revision: u64,
        permissions: SharingPermissions,
    ) -> Result<PolicyStatus, String> {
        let mut state = self.state.lock().await;
        let policy = state
            .running
            .as_ref()
            .ok_or("Start sharing before changing permissions")?
            .policy_control()
            .update(PolicyUpdate {
                expected_revision,
                permissions: permissions.into(),
                key: KeyUpdate::Keep,
            })
            .map_err(|error| match error {
                share_domain::Error::Conflict => {
                    "The sharing permissions changed; refresh and try again"
                }
                share_domain::Error::Forbidden => "Set an access key before enabling deletion",
                share_domain::Error::Unsupported => {
                    "Restart sharing with the required feature modules available"
                }
                _ => "The sharing permissions could not be changed",
            })?;
        if let Some(settings) = &mut state.active_settings {
            settings.uploads = policy.permissions.upload;
            settings.manage = policy.permissions.manage;
        }
        Ok(policy)
    }

    pub async fn stop(&self) -> Result<HostStatus, String> {
        let mut state = self.state.lock().await;
        if let Some(diagnostics) = state.diagnostics.take() {
            diagnostics.stop();
        }
        state.addresses.clear();
        state.endpoints.clear();
        state.active_settings = None;
        state.tools = None;
        let tools = state.tools_running.take();
        let running = state.running.take();
        if let Some(server) = &tools {
            server.request_stop();
        }
        if let Some(server) = &running {
            server.request_stop();
        }
        let tools_result = if let Some(server) = tools {
            server.stop().await
        } else {
            Ok(())
        };
        let files_result = if let Some(server) = running {
            server.stop().await
        } else {
            Ok(())
        };
        if tools_result.is_err() || files_result.is_err() {
            return Err("The service could not shut down cleanly".into());
        }
        Ok(state.status(self.capabilities))
    }

    pub async fn diagnostic_status(&self) -> DiagnosticStatus {
        self.state
            .lock()
            .await
            .diagnostics
            .as_ref()
            .map(|diagnostics| diagnostics.status())
            .unwrap_or_default()
    }

    pub async fn set_diagnostic_mode(&self, enabled: bool) -> Result<DiagnosticStatus, String> {
        let state = self.state.lock().await;
        match &state.diagnostics {
            Some(diagnostics) => Ok(diagnostics.set_enabled(enabled)),
            None if !enabled => Ok(DiagnosticStatus::default()),
            None => Err("Start sharing before enabling local diagnostics".into()),
        }
    }

    pub async fn set_download_buffer(&self, kib: usize) -> Result<DiagnosticStatus, String> {
        let state = self.state.lock().await;
        state
            .diagnostics
            .as_ref()
            .ok_or("Start sharing before changing local diagnostics")?
            .set_buffer(Some(kib))
    }

    pub async fn reset_diagnostic_settings(&self) -> Result<DiagnosticStatus, String> {
        let state = self.state.lock().await;
        state
            .diagnostics
            .as_ref()
            .ok_or("Start sharing before changing local diagnostics")?
            .set_buffer(None)
    }

    pub async fn cancel_diagnostic_test(&self) -> Result<DiagnosticStatus, String> {
        Ok(self
            .state
            .lock()
            .await
            .diagnostics
            .as_ref()
            .map(|diagnostics| diagnostics.cancel())
            .unwrap_or_default())
    }

    pub async fn run_diagnostic_test(
        &self,
        path: String,
        connections: usize,
    ) -> Result<DiagnosticReport, String> {
        self.begin_diagnostic_test(path, connections)
            .await?
            .run()
            .await
    }

    /// Validate and acquire the single probe under lifecycle ownership without
    /// waiting for any socket work. The returned handle owns that work.
    pub async fn begin_diagnostic_test(
        &self,
        path: String,
        connections: usize,
    ) -> Result<DiagnosticTask, String> {
        let state = self.state.lock().await;
        Ok(DiagnosticTask {
            probe: state
                .diagnostics
                .as_ref()
                .ok_or("Start sharing before running a local test")?
                .begin(path, connections)?,
        })
    }

    pub async fn status(&self) -> HostStatus {
        self.state.lock().await.status(self.capabilities)
    }

    /// Labelled share addresses in recommended order while running; this
    /// device is last. `HostStatus::addresses` lists the same LAN URLs.
    pub async fn endpoints(&self) -> Vec<ShareEndpoint> {
        self.state.lock().await.endpoints.clone()
    }

    pub async fn transfer_control(&self) -> Option<share_http::TransferControl> {
        self.state
            .lock()
            .await
            .running
            .as_ref()
            .map(RunningServer::transfer_control)
    }
}

fn checked_root(root: PathBuf) -> Result<PathBuf, String> {
    let root = root
        .canonicalize()
        .map_err(|_| "The selected folder is unavailable")?;
    if !root.is_dir() {
        return Err("Choose a folder to share".into());
    }
    Ok(root)
}

/// Packaged resources are authoritative. A checked build-time repository path
/// is permitted only with debug assertions, never as a release cwd fallback.
pub fn resolve_web_dir(resources: &Path, debug_fallback: Option<&Path>) -> Result<PathBuf, String> {
    let packaged = resources.join("web");
    if checked_assets(&packaged) {
        return Ok(packaged);
    }
    if cfg!(debug_assertions) {
        if let Some(fallback) = debug_fallback.filter(|path| checked_assets(path)) {
            return Ok(fallback.to_path_buf());
        }
    }
    Err("The packaged web assets are missing or incomplete".into())
}

fn checked_assets(path: &Path) -> bool {
    path.join("index.html").is_file() && path.join("_next").is_dir()
}
