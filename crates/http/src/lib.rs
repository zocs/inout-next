//! Independent HTTP host. Applications may inject any [`FileStore`] through
//! [`start_with_store`] or [`router_with_store`] without exposing ambient roots.
mod activity;
mod service_links;
mod tools;
pub use service_links::{ServiceLinks, ServicePorts};
pub use tools::{SharedText, ToolsControl, MAX_SHARED_TEXT_BYTES};
mod assets;
mod auth;
mod download;
mod policy;
mod routes;
mod transfers;
pub use activity::{AccessControl, AccessRecord};

pub use assets::WebBundle;
pub use download::{DownloadBufferError, DownloadControl, DEFAULT_DOWNLOAD_BUFFER_KIB};
pub use policy::{KeyUpdate, PolicyControl, PolicyStatus, PolicyUpdate};
pub use transfers::{
    TransferControl, TransferKind, TransferRecord, TransferSnapshot, TransferState,
};

use axum::{
    body::HttpBody,
    extract::{DefaultBodyLimit, Request, State},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    Router,
};
use share_domain::{Error, ModuleRegistry, Permissions, Product};
use share_storage::{FileStore, FsStore};
use std::{net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};
use tokio::task::JoinHandle;
use tokio_util::{sync::CancellationToken, task::TaskTracker};

/// A policy default, not a streaming or integer-size restriction.
pub const DEFAULT_MAX_UPLOAD_BYTES: u64 = 1024 * 1024 * 1024 * 1024;

#[derive(Clone)]
pub struct ServerConfig {
    pub root: PathBuf,
    pub listen: SocketAddr,
    pub web_dir: Option<PathBuf>,
    /// Compiled-in pages. When present they are served instead of `web_dir`,
    /// which is then never opened.
    pub web_bundle: Option<WebBundle>,
    pub key: Option<String>,
    pub writable: bool,
    pub permissions: Option<Permissions>,
    pub modules: Vec<String>,
    pub max_upload_bytes: u64,
    pub product: Product,
    pub download_control: DownloadControl,
    pub transfer_control: TransferControl,
    pub access_control: AccessControl,
    pub tools_control: ToolsControl,
    /// Delegate authentication to a sibling listener without duplicating cookie stores.
    pub authentication: Option<PolicyControl>,
    pub service_links: ServiceLinks,
}
impl ServerConfig {
    pub fn new(root: PathBuf, listen: SocketAddr) -> Self {
        Self {
            root,
            listen,
            web_dir: None,
            web_bundle: None,
            key: None,
            writable: false,
            permissions: None,
            modules: vec!["files".into(), "uploads".into(), "manage".into()],
            max_upload_bytes: DEFAULT_MAX_UPLOAD_BYTES,
            product: Product::default(),
            download_control: DownloadControl::default(),
            transfer_control: TransferControl::default(),
            access_control: AccessControl::default(),
            tools_control: ToolsControl::default(),
            authentication: None,
            service_links: ServiceLinks::default(),
        }
    }
    fn validate(&self) -> Result<ModuleRegistry, ServerError> {
        if self.key.as_ref().is_some_and(|key| key.trim().is_empty()) {
            return Err(ServerError::Policy);
        }
        ModuleRegistry::new(&self.modules).map_err(ServerError::Domain)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("Access keys must be nonempty; deletion requires a configured key")]
    Policy,
    #[error("Invalid service configuration: {0}")]
    Domain(Error),
    #[error("The shared folder is unavailable: {0}")]
    Root(Error),
    #[error("The web resources are unavailable or not separate from the shared folder: {0}")]
    Assets(Error),
    #[error("Server network operation failed")]
    Io(#[source] std::io::Error),
    #[error("Server task failed")]
    Task,
    #[error("Shutdown did not drain pending requests")]
    Shutdown,
}

pub struct RunningServer {
    address: SocketAddr,
    cancellation: CancellationToken,
    task: Option<JoinHandle<Result<(), std::io::Error>>>,
    requests: TaskTracker,
    download_control: DownloadControl,
    policy: PolicyControl,
    transfers: TransferControl,
    tools: ToolsControl,
    service_links: ServiceLinks,
    file_service: bool,
}
impl RunningServer {
    pub fn address(&self) -> SocketAddr {
        self.address
    }
    pub fn download_control(&self) -> DownloadControl {
        self.download_control.clone()
    }
    pub fn policy_control(&self) -> PolicyControl {
        self.policy.clone()
    }
    pub fn transfer_control(&self) -> TransferControl {
        self.transfers.clone()
    }
    pub fn request_stop(&self) {
        self.service_links.bind(self.file_service, None);
        self.tools.close();
        self.cancellation.cancel();
        self.requests.close();
    }
    /// Cancel and drain requests for at most two seconds, then release the
    /// listener. A missed deadline returns Shutdown rather than false success.
    pub async fn stop(mut self) -> Result<(), ServerError> {
        self.request_stop();
        if let Some(mut task) = self.task.take() {
            let drained = async {
                self.requests.wait().await;
                (&mut task).await
            };
            match tokio::time::timeout(Duration::from_secs(2), drained).await {
                Ok(Ok(Ok(()))) => Ok(()),
                Ok(Ok(Err(error))) => Err(ServerError::Io(error)),
                Ok(Err(_)) => Err(ServerError::Task),
                Err(_) => {
                    task.abort();
                    let _ = task.await;
                    Err(ServerError::Shutdown)
                }
            }
        } else {
            Ok(())
        }
    }
}
impl Drop for RunningServer {
    fn drop(&mut self) {
        self.request_stop();
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

#[derive(Clone)]
struct AppState {
    store: Arc<dyn FileStore>,
    product: Product,
    registry: ModuleRegistry,
    max_upload_bytes: u64,
    policy: PolicyControl,
    transfers: TransferControl,
    cancellation: CancellationToken,
    download_control: DownloadControl,
    tools: ToolsControl,
    authentication: Option<PolicyControl>,
    service_links: ServiceLinks,
}
impl AppState {
    fn authorization(&self, captured: &Arc<auth::Auth>) -> Arc<auth::Auth> {
        self.authentication
            .as_ref()
            .map(|control| control.snapshot().auth.clone())
            .unwrap_or_else(|| captured.clone())
    }
}

pub async fn start(config: ServerConfig) -> Result<RunningServer, ServerError> {
    config.validate()?;
    let root = config.root.clone();
    let store = Arc::new(
        tokio::task::spawn_blocking(move || FsStore::new(root))
            .await
            .map_err(|_| ServerError::Task)?
            .map_err(ServerError::Root)?,
    );
    start_with_store(config, store).await
}

/// Native/CLI startup: try at most 20 consecutive ports, retrying only a real
/// address-in-use bind failure. Port zero still requests one OS-assigned port.
pub async fn start_with_port_fallback(config: ServerConfig) -> Result<RunningServer, ServerError> {
    config.validate()?;
    let root = config.root.clone();
    let store = Arc::new(
        tokio::task::spawn_blocking(move || FsStore::new(root))
            .await
            .map_err(|_| ServerError::Task)?
            .map_err(ServerError::Root)?,
    );
    start_with_store_bind(config, store, 20).await
}

/// Start with a replaceable storage provider; `config.root` is never opened here.
/// A platform host can use document providers or a remote/test backend.
pub async fn start_with_store(
    config: ServerConfig,
    store: Arc<dyn FileStore>,
) -> Result<RunningServer, ServerError> {
    start_with_store_bind(config, store, 1).await
}

pub async fn start_with_store_with_port_fallback(
    config: ServerConfig,
    store: Arc<dyn FileStore>,
) -> Result<RunningServer, ServerError> {
    start_with_store_bind(config, store, 20).await
}

async fn start_with_store_bind(
    config: ServerConfig,
    store: Arc<dyn FileStore>,
    attempts: usize,
) -> Result<RunningServer, ServerError> {
    let download_control = config.download_control.clone();
    let transfers = config.transfer_control.clone();
    let cancellation = CancellationToken::new();
    let requests = TaskTracker::new();
    let build_config = config.clone();
    let build_cancel = cancellation.clone();
    let build_requests = requests.clone();
    let (router, policy) = tokio::task::spawn_blocking(move || {
        build_router(&build_config, store, build_cancel, build_requests)
    })
    .await
    .map_err(|_| ServerError::Task)??;
    let mut address = config.listen;
    let mut remaining = attempts;
    let listener = loop {
        match tokio::net::TcpListener::bind(address).await {
            Ok(listener) => break listener,
            Err(error) => {
                remaining -= 1;
                if error.kind() != std::io::ErrorKind::AddrInUse
                    || remaining == 0
                    || address.port() == 0
                {
                    return Err(ServerError::Io(error));
                }
                let Some(port) = address.port().checked_add(1) else {
                    return Err(ServerError::Io(error));
                };
                address.set_port(port);
            }
        }
    };
    let address = listener.local_addr().map_err(ServerError::Io)?;
    let file_service = config.modules.iter().any(|id| id == "files");
    config
        .service_links
        .bind(file_service, Some(address.port()));
    let stop = cancellation.clone();
    let task = tokio::spawn(async move {
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(stop.cancelled_owned())
        .await
    });
    Ok(RunningServer {
        address,
        cancellation,
        task: Some(task),
        requests,
        download_control,
        policy,
        transfers,
        tools: config.tools_control.clone(),
        service_links: config.service_links.clone(),
        file_service,
    })
}

/// Build the same API without binding a listener. Storage owns all user-file I/O.
pub fn router_with_store(
    config: &ServerConfig,
    store: Arc<dyn FileStore>,
) -> Result<Router, ServerError> {
    router_with_store_and_policy(config, store).map(|(router, _)| router)
}

/// The injected-provider router and its application-owned admission control.
pub fn router_with_store_and_policy(
    config: &ServerConfig,
    store: Arc<dyn FileStore>,
) -> Result<(Router, PolicyControl), ServerError> {
    build_router(config, store, CancellationToken::new(), TaskTracker::new())
}
fn build_router(
    config: &ServerConfig,
    store: Arc<dyn FileStore>,
    cancellation: CancellationToken,
    requests: TaskTracker,
) -> Result<(Router, PolicyControl), ServerError> {
    let registry = config.validate()?;
    let permissions = config.permissions.clone().unwrap_or_else(|| {
        let mut permissions = registry.permissions(config.writable);
        permissions.delete &= config.key.is_some();
        permissions
    });
    let policy = PolicyControl::new(registry.clone(), permissions, config.key.as_deref()).map_err(
        |error| {
            if error == Error::Forbidden {
                ServerError::Policy
            } else {
                ServerError::Domain(error)
            }
        },
    )?;
    let public_assets = if let Some(bundle) = &config.web_bundle {
        Some(bundle.clone())
    } else if let Some(web_dir) = &config.web_dir {
        Some(
            WebBundle::from_snapshot(store.web_assets(web_dir).map_err(ServerError::Assets)?)
                .map_err(ServerError::Assets)?,
        )
    } else {
        None
    };
    let request_control = RequestControl {
        cancellation: cancellation.clone(),
        requests,
        access: config.access_control.clone(),
    };
    let state = AppState {
        registry,
        store,
        product: config.product.clone(),
        max_upload_bytes: config.max_upload_bytes,
        policy: policy.clone(),
        transfers: config.transfer_control.clone(),
        cancellation,
        download_control: config.download_control.clone(),
        tools: config.tools_control.clone(),
        authentication: config.authentication.clone(),
        service_links: config.service_links.clone(),
    };
    let api = routes::mount(&state)
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(state);
    let router = Router::new()
        .nest("/api/v1", api)
        .fallback(routes::not_found);
    let router = if let Some(assets) = public_assets {
        router.fallback(move |request: Request| {
            let assets = assets.clone();
            async move { assets.serve(request) }
        })
    } else {
        router
    };
    Ok((
        router.layer(middleware::from_fn_with_state(
            request_control,
            cancel_requests,
        )),
        policy,
    ))
}

#[derive(Clone)]
struct RequestControl {
    cancellation: CancellationToken,
    requests: TaskTracker,
    access: AccessControl,
}

async fn cancel_requests(
    State(control): State<RequestControl>,
    request: Request,
    next: Next,
) -> Response {
    let _tracked = control.requests.token();
    let peer = request
        .extensions()
        .get::<axum::extract::ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip().to_string());
    let method = request.method().as_str().to_owned();
    // Keep only the route, never credentials, cookies, query strings or filenames.
    let route = match request.uri().path() {
        "/" | "/index.html" => Some("/"),
        "/api/v1/session" => Some("/api/v1/session"),
        "/api/v1/entries" => Some("/api/v1/entries"),
        "/api/v1/content" => Some("/api/v1/content"),
        "/api/v1/directories" => Some("/api/v1/directories"),
        "/api/v1/operations" => Some("/api/v1/operations"),
        _ => None,
    };
    // An early rejection can leave an upload body unread. Advertise closure
    // before Hyper drops that body so HTTP/1 clients do not reuse the socket.
    // Do not drain untrusted data or send connection-specific HTTP/2 headers.
    let close_on_error = matches!(
        request.version(),
        http::Version::HTTP_10 | http::Version::HTTP_11
    ) && !request.body().is_end_stream();
    // Dropping next.run drops body extractors, provider futures and any staging
    // guards they own. Bias cancellation so stopped requests cannot start work.
    let mut response = tokio::select! {
        biased;
        _ = control.cancellation.cancelled() => routes::ApiError::from(Error::Conflict).into_response(),
        response = next.run(request) => response,
    };
    if close_on_error
        && (response.status().is_client_error() || response.status().is_server_error())
    {
        response.headers_mut().insert(
            http::header::CONNECTION,
            http::HeaderValue::from_static("close"),
        );
    }
    if let Some(route) = route {
        control
            .access
            .record(peer, method, route, response.status().as_u16());
    }
    response
}
