use futures_util::FutureExt;
use share_host::{
    HostController, HostSession, Interrupt, ProblemAction, ProblemReason, SessionCommand,
    SharingPermissions, StartOptions, StartReason,
};
use share_http::{TransferControl, TransferRecord, TransferState, WebBundle};
use std::{future::Future, panic::AssertUnwindSafe, path::Path, pin::Pin, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

const DEADLINE: Duration = Duration::from_secs(3);
static PAGES: &[(&str, &[u8])] = &[("index.html", b"permissions fixture")];
type Check<'a> = Pin<Box<dyn Future<Output = ()> + 'a>>;

fn controller(live: bool) -> HostController {
    let host = HostController::new_embedded(WebBundle::from_static(PAGES).unwrap());
    if live {
        host.with_live_permissions()
    } else {
        host
    }
}

// Even a failed assertion stops the listener owned by this test before unwinding.
async fn on_host(
    live: bool,
    check: impl for<'a> FnOnce(&'a HostController, &'a Path) -> Check<'a>,
) {
    let root = tempfile::tempdir().unwrap();
    let host = controller(live);
    host.select_root(root.path().to_owned()).await.unwrap();
    let result = AssertUnwindSafe(check(&host, root.path()))
        .catch_unwind()
        .await;
    let stopped = host.stop().await;
    if let Err(panic) = result {
        std::panic::resume_unwind(panic);
    }
    assert!(stopped.is_ok(), "owned host must stop cleanly");
}

async fn on_session(check: impl for<'a> FnOnce(&'a mut HostSession, &'a Path) -> Check<'a>) {
    let root = tempfile::tempdir().unwrap();
    let mut session = HostSession::new(controller(true));
    let result = AssertUnwindSafe(check(&mut session, root.path()))
        .catch_unwind()
        .await;
    session.shutdown().await;
    if let Err(panic) = result {
        std::panic::resume_unwind(panic);
    }
    assert!(!session.snapshot().host.running);
}

async fn request(url: &str, method: &str, path: &str, extra: &str, body: &str) -> String {
    tokio::time::timeout(DEADLINE, async {
        let address = url.strip_prefix("http://").unwrap();
        let mut client = TcpStream::connect(address).await.unwrap();
        client.write_all(format!(
            "{method} {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\nContent-Length: {}\r\n{extra}\r\n{body}",
            body.len()
        ).as_bytes()).await.unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).await.unwrap();
        response
    })
    .await
    .expect("TCP request must finish within its deadline")
}

fn status(response: &str, expected: u16) {
    assert!(
        response.starts_with(&format!("HTTP/1.1 {expected}")),
        "{response}"
    );
}

async fn operation(url: &str, action: &str, source: &str, destination: &str) -> String {
    request(
        url,
        "POST",
        "/api/v1/operations",
        "Content-Type: application/json\r\n",
        &serde_json::json!({"action": action, "source": source, "destination": destination})
            .to_string(),
    )
    .await
}

async fn paused_upload(
    url: &str,
    path: &str,
    control: &TransferControl,
) -> (TcpStream, TransferRecord) {
    tokio::time::timeout(DEADLINE, async {
        let address = url.strip_prefix("http://").unwrap();
        let mut client = TcpStream::connect(address).await.unwrap();
        client.write_all(format!(
            "PUT /api/v1/content?path={path} HTTP/1.1\r\nHost: {address}\r\nContent-Length: 6\r\nConnection: close\r\n\r\nabc"
        ).as_bytes()).await.unwrap();
        loop {
            if let Some(record) = control.snapshot().records.into_iter().find(|record| {
                record.path == path && record.state == TransferState::Active && record.bytes == 3
            }) {
                return (client, record);
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("real partial upload must be admitted and consume its prefix")
}

async fn finish_upload(mut client: TcpStream) -> String {
    tokio::time::timeout(DEADLINE, async {
        client.write_all(b"def").await.unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).await.unwrap();
        response
    })
    .await
    .expect("admitted upload must finish within its deadline")
}

#[tokio::test]
async fn opt_in_readonly_start_denies_writes_then_enables_only_upload_admission() {
    on_host(true, |host, root| {
        Box::pin(async move {
            std::fs::write(root.join("seed.txt"), b"readable bytes").unwrap();
            let started = host
                .start_with_permissions_checked(
                    StartOptions {
                        uploads: true,
                        manage: true,
                        ..Default::default()
                    },
                    SharingPermissions::default(),
                )
                .await
                .unwrap();
            let url = started.manager_url.unwrap();
            let context = request(&url, "GET", "/api/v1/context", "", "").await;
            status(&context, 200);
            let context: serde_json::Value =
                serde_json::from_str(context.split_once("\r\n\r\n").unwrap().1).unwrap();
            assert_eq!(
                context["modules"],
                serde_json::json!(["files", "uploads", "manage"])
            );
            assert_eq!(
                context["permissions"],
                serde_json::json!({
                    "list": true, "download": true, "upload": false,
                    "manage": false, "rename": false, "delete": false,
                })
            );
            status(
                &request(&url, "GET", "/api/v1/entries?path=", "", "").await,
                200,
            );
            let download = request(&url, "GET", "/api/v1/content?path=seed.txt", "", "").await;
            status(&download, 200);
            assert!(download.ends_with("readable bytes"));
            status(
                &request(
                    &url,
                    "PUT",
                    "/api/v1/content?path=blocked.txt",
                    "",
                    "denied",
                )
                .await,
                403,
            );
            assert!(!root.join("blocked.txt").exists());
            status(
                &request(
                    &url,
                    "POST",
                    "/api/v1/directories",
                    "Content-Type: application/json\r\n",
                    r#"{"path":"denied"}"#,
                )
                .await,
                403,
            );
            status(
                &operation(&url, "rename", "seed.txt", "renamed.txt").await,
                403,
            );

            let policy = host
                .update_permissions(
                    1,
                    SharingPermissions {
                        upload: true,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            assert_eq!(policy.revision, 2);
            assert!(
                policy.permissions.list && policy.permissions.download && policy.permissions.upload
            );
            assert!(
                !policy.permissions.manage
                    && !policy.permissions.rename
                    && !policy.permissions.delete
            );
            let active = host.status().await.active_settings.unwrap();
            assert!(active.uploads && !active.manage);
            status(
                &request(
                    &url,
                    "PUT",
                    "/api/v1/content?path=allowed.txt",
                    "",
                    "exact enabled bytes",
                )
                .await,
                201,
            );
            assert_eq!(
                std::fs::read(root.join("allowed.txt")).unwrap(),
                b"exact enabled bytes"
            );
            status(
                &request(
                    &url,
                    "POST",
                    "/api/v1/directories",
                    "Content-Type: application/json\r\n",
                    r#"{"path":"still-denied"}"#,
                )
                .await,
                403,
            );
            status(
                &operation(&url, "rename", "seed.txt", "renamed.txt").await,
                403,
            );
            status(
                &request(&url, "DELETE", "/api/v1/entries?path=allowed.txt", "", "").await,
                403,
            );
        })
    })
    .await;
}

#[tokio::test]
async fn manage_and_rename_admission_remain_independent_of_each_other_and_upload() {
    on_host(true, |host, root| {
        Box::pin(async move {
            std::fs::write(root.join("seed.txt"), b"independent bytes").unwrap();
            let started = host
                .start_with_permissions_checked(
                    StartOptions::default(),
                    SharingPermissions {
                        manage: true,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            let url = started.manager_url.unwrap();
            let response = request(&url, "GET", "/api/v1/context", "", "").await;
            status(&response, 200);
            let context: serde_json::Value =
                serde_json::from_str(response.split_once("\r\n\r\n").unwrap().1).unwrap();
            let can_move = context["capabilities"]["file_move"].as_bool().unwrap();
            assert_eq!(
                context["permissions"],
                serde_json::json!({
                    "list": true, "download": true, "upload": false,
                    "manage": true, "rename": false, "delete": false,
                })
            );
            status(
                &request(
                    &url,
                    "POST",
                    "/api/v1/directories",
                    "Content-Type: application/json\r\n",
                    r#"{"path":"folder"}"#,
                )
                .await,
                201,
            );
            assert!(root.join("folder").is_dir());
            status(&operation(&url, "copy", "seed.txt", "copy.txt").await, 200);
            assert_eq!(
                std::fs::read(root.join("copy.txt")).unwrap(),
                b"independent bytes"
            );
            status(
                &operation(&url, "move", "copy.txt", "folder/moved.txt").await,
                if can_move { 200 } else { 501 },
            );
            if can_move {
                assert!(!root.join("copy.txt").exists());
                assert_eq!(
                    std::fs::read(root.join("folder/moved.txt")).unwrap(),
                    b"independent bytes"
                );
            } else {
                assert_eq!(
                    std::fs::read(root.join("copy.txt")).unwrap(),
                    b"independent bytes"
                );
                assert!(!root.join("folder/moved.txt").exists());
            }
            status(
                &operation(&url, "rename", "seed.txt", "renamed.txt").await,
                403,
            );
            status(
                &request(&url, "PUT", "/api/v1/content?path=denied.txt", "", "denied").await,
                403,
            );

            host.update_permissions(
                1,
                SharingPermissions {
                    rename: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
            let active = host.status().await.active_settings.unwrap();
            assert!(!active.uploads && !active.manage);
            let response = request(&url, "GET", "/api/v1/context", "", "").await;
            status(&response, 200);
            let context: serde_json::Value =
                serde_json::from_str(response.split_once("\r\n\r\n").unwrap().1).unwrap();
            assert_eq!(context["capabilities"]["file_move"], can_move);
            assert_eq!(context["policy_revision"], 2);
            assert_eq!(
                context["permissions"],
                serde_json::json!({
                    "list": true, "download": true, "upload": false,
                    "manage": false, "rename": true, "delete": false,
                })
            );
            status(
                &operation(&url, "rename", "seed.txt", "renamed.txt").await,
                if can_move { 200 } else { 501 },
            );
            let retained = if can_move {
                assert!(!root.join("seed.txt").exists());
                "renamed.txt"
            } else {
                assert!(!root.join("renamed.txt").exists());
                "seed.txt"
            };
            assert_eq!(
                std::fs::read(root.join(retained)).unwrap(),
                b"independent bytes"
            );
            status(
                &operation(&url, "copy", retained, "denied-copy.txt").await,
                403,
            );
            status(
                &operation(&url, "move", retained, "folder/denied.txt").await,
                403,
            );
            status(
                &request(
                    &url,
                    "POST",
                    "/api/v1/directories",
                    "Content-Type: application/json\r\n",
                    r#"{"path":"denied"}"#,
                )
                .await,
                403,
            );
            status(
                &request(&url, "PUT", "/api/v1/content?path=denied.txt", "", "denied").await,
                403,
            );
            status(
                &request(
                    &url,
                    "DELETE",
                    &format!("/api/v1/entries?path={retained}"),
                    "",
                    "",
                )
                .await,
                403,
            );
            assert!(!root.join("denied-copy.txt").exists() && !root.join("denied.txt").exists());
            assert!(!root.join("folder/denied.txt").exists() && !root.join("denied").exists());
            assert_eq!(
                std::fs::read(root.join(retained)).unwrap(),
                b"independent bytes"
            );
        })
    })
    .await;
}

#[tokio::test]
async fn disabling_upload_preserves_admitted_bytes_listener_diagnostics_and_receipt_control() {
    on_host(true, |host, root| {
        Box::pin(async move {
            let started = host
                .start_with_permissions_checked(
                    StartOptions::default(),
                    SharingPermissions {
                        upload: true,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            let url = started.manager_url.clone().unwrap();
            let endpoints = host.endpoints().await;
            let control = host.transfer_control().await.unwrap();
            let mut changes = control.subscribe();
            host.set_diagnostic_mode(true).await.unwrap();
            host.set_download_buffer(64).await.unwrap();
            let diagnostics = serde_json::to_value(host.diagnostic_status().await).unwrap();
            let (client, admitted) = paused_upload(&url, "admitted.bin", &control).await;
            changes.borrow_and_update();
            assert_eq!(admitted.policy_revision, 1);

            let policy = host
                .update_permissions(1, SharingPermissions::default())
                .await
                .unwrap();
            assert_eq!(policy.revision, 2);
            let updated = host.status().await;
            assert_eq!(updated.manager_url, started.manager_url);
            assert_eq!(updated.root, started.root);
            assert_eq!(host.endpoints().await, endpoints);
            assert!(!updated.active_settings.unwrap().uploads);
            assert_eq!(
                serde_json::to_value(host.diagnostic_status().await).unwrap(),
                diagnostics
            );
            let current_control = host.transfer_control().await.unwrap();
            assert_eq!(current_control.snapshot(), control.snapshot());
            status(
                &request(
                    &url,
                    "PUT",
                    "/api/v1/content?path=subsequent.bin",
                    "",
                    "denied bytes",
                )
                .await,
                403,
            );
            assert!(!root.join("subsequent.bin").exists());
            let response = finish_upload(client).await;
            status(&response, 201);
            assert!(response
                .to_ascii_lowercase()
                .contains("x-policy-revision: 1\r\n"));
            assert_eq!(std::fs::read(root.join("admitted.bin")).unwrap(), b"abcdef");
            tokio::time::timeout(DEADLINE, changes.changed())
                .await
                .unwrap()
                .unwrap();
            let finished = control.snapshot();
            assert_eq!(current_control.snapshot(), finished);
            assert_eq!(finished.active, 0);
            assert_eq!(finished.records.len(), 1);
            assert_eq!(finished.records[0].id, admitted.id);
            assert_eq!(finished.records[0].policy_revision, 1);
            assert_eq!(finished.records[0].bytes, 6);
            assert_eq!(finished.records[0].state, TransferState::Published);
            let context = request(&url, "GET", "/api/v1/context", "", "").await;
            status(&context, 200);
            assert!(
                context.contains("\"policy_revision\":2") && context.contains("\"upload\":false")
            );
        })
    })
    .await;
}

#[tokio::test]
async fn stale_unkeyed_and_stopped_policy_edits_change_no_policy_or_active_settings() {
    on_host(true, |host, root| {
        Box::pin(async move {
            assert!(host.policy_status().await.is_none());
            assert!(host
                .update_permissions(
                    1,
                    SharingPermissions {
                        upload: true,
                        ..Default::default()
                    }
                )
                .await
                .is_err());
            assert!(host.policy_status().await.is_none());
            let rejected = host
                .start_with_permissions_checked(
                    StartOptions::default(),
                    SharingPermissions {
                        delete: true,
                        ..Default::default()
                    },
                )
                .await
                .err()
                .unwrap();
            assert_eq!(rejected.reason, StartReason::Key);
            assert!(!host.status().await.running && host.policy_status().await.is_none());
            let started = host
                .start_with_permissions_checked(
                    StartOptions::default(),
                    SharingPermissions::default(),
                )
                .await
                .unwrap();
            let url = started.manager_url.unwrap();
            host.update_permissions(
                1,
                SharingPermissions {
                    upload: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
            let before = host.policy_status().await.unwrap();
            let settings = host.status().await;
            assert!(host
                .update_permissions(1, SharingPermissions::default())
                .await
                .is_err());
            assert_eq!(host.policy_status().await.unwrap(), before);
            assert!(host
                .update_permissions(
                    2,
                    SharingPermissions {
                        delete: true,
                        ..Default::default()
                    }
                )
                .await
                .is_err());
            assert_eq!(host.policy_status().await.unwrap(), before);
            assert!(host.status().await == settings);
            status(
                &request(
                    &url,
                    "PUT",
                    "/api/v1/content?path=still-enabled.txt",
                    "",
                    "accepted after rejection",
                )
                .await,
                201,
            );
            assert_eq!(
                std::fs::read(root.join("still-enabled.txt")).unwrap(),
                b"accepted after rejection"
            );
            status(
                &request(
                    &url,
                    "DELETE",
                    "/api/v1/entries?path=still-enabled.txt",
                    "",
                    "",
                )
                .await,
                403,
            );
            host.stop().await.unwrap();
            assert!(host.policy_status().await.is_none());
            assert!(host
                .update_permissions(2, SharingPermissions::default())
                .await
                .is_err());
            assert!(host.status().await.active_settings.is_none());
        })
    })
    .await;
}

#[tokio::test]
async fn keyed_delete_can_be_enabled_independently_and_keeps_authentication_and_key_private() {
    on_host(true, |host, root| {
        Box::pin(async move {
            let key = "permissions-private-key";
            std::fs::write(root.join("delete.txt"), b"delete only when authenticated").unwrap();
            let started = host
                .start_with_permissions_checked(
                    StartOptions {
                        key: Some(key.into()),
                        ..Default::default()
                    },
                    SharingPermissions::default(),
                )
                .await
                .unwrap();
            let url = started.manager_url.unwrap();
            let enabled = host
                .update_permissions(
                    1,
                    SharingPermissions {
                        delete: true,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            assert!(enabled.auth_required && enabled.permissions.delete);
            assert!(
                !enabled.permissions.upload
                    && !enabled.permissions.manage
                    && !enabled.permissions.rename
            );
            status(
                &request(&url, "DELETE", "/api/v1/entries?path=delete.txt", "", "").await,
                401,
            );
            status(
                &request(
                    &url,
                    "DELETE",
                    "/api/v1/entries?path=delete.txt",
                    "Authorization: Bearer wrong\r\n",
                    "",
                )
                .await,
                401,
            );
            assert_eq!(
                std::fs::read(root.join("delete.txt")).unwrap(),
                b"delete only when authenticated"
            );
            let auth = format!("Authorization: Bearer {key}\r\n");
            status(
                &request(
                    &url,
                    "PUT",
                    "/api/v1/content?path=denied.txt",
                    &auth,
                    "denied",
                )
                .await,
                403,
            );
            status(
                &request(&url, "DELETE", "/api/v1/entries?path=delete.txt", &auth, "").await,
                204,
            );
            assert!(!root.join("delete.txt").exists());
            let disabled = host
                .update_permissions(2, SharingPermissions::default())
                .await
                .unwrap();
            std::fs::write(root.join("retained.txt"), b"retained").unwrap();
            status(
                &request(
                    &url,
                    "DELETE",
                    "/api/v1/entries?path=retained.txt",
                    &auth,
                    "",
                )
                .await,
                403,
            );
            assert_eq!(
                std::fs::read(root.join("retained.txt")).unwrap(),
                b"retained"
            );
            let serialized =
                serde_json::to_string(&(enabled, disabled, host.status().await)).unwrap();
            assert!(!serialized.contains(key) && !serialized.contains("\"key\""));
        })
    })
    .await;
}

#[tokio::test]
async fn legacy_module_availability_is_fixed_and_rejected_enables_do_not_change_admission() {
    on_host(false, |host, root| {
        Box::pin(async move {
            let started = host.start_checked(StartOptions::default()).await.unwrap();
            let url = started.manager_url.unwrap();
            let before = host.policy_status().await.unwrap();
            for permissions in [
                SharingPermissions {
                    upload: true,
                    ..Default::default()
                },
                SharingPermissions {
                    manage: true,
                    ..Default::default()
                },
                SharingPermissions {
                    rename: true,
                    ..Default::default()
                },
            ] {
                assert!(host.update_permissions(1, permissions).await.is_err());
                assert_eq!(host.policy_status().await.unwrap(), before);
            }
            status(
                &request(
                    &url,
                    "PUT",
                    "/api/v1/content?path=absent.txt",
                    "",
                    "no module",
                )
                .await,
                405,
            );
            status(
                &request(
                    &url,
                    "POST",
                    "/api/v1/directories",
                    "Content-Type: application/json\r\n",
                    r#"{"path":"absent"}"#,
                )
                .await,
                404,
            );
            assert!(!root.join("absent.txt").exists() && !root.join("absent").exists());
            let context = request(&url, "GET", "/api/v1/context", "", "").await;
            assert!(context.contains("\"modules\":[\"files\"]"));
            host.stop().await.unwrap();

            let started = host
                .start_checked(StartOptions {
                    manage: true,
                    ..Default::default()
                })
                .await
                .unwrap();
            let policy = host.policy_status().await.unwrap();
            assert!(
                policy.permissions.manage
                    && policy.permissions.rename
                    && !policy.permissions.delete
            );
            assert!(!policy.permissions.upload);
            let url = started.manager_url.unwrap();
            assert!(host
                .update_permissions(
                    1,
                    SharingPermissions {
                        upload: true,
                        ..Default::default()
                    }
                )
                .await
                .is_err());
            assert_eq!(host.policy_status().await.unwrap(), policy);
            status(
                &request(
                    &url,
                    "POST",
                    "/api/v1/directories",
                    "Content-Type: application/json\r\n",
                    r#"{"path":"legacy-manage"}"#,
                )
                .await,
                201,
            );
            assert!(root.join("legacy-manage").is_dir());
            host.stop().await.unwrap();
            host.start_checked(StartOptions {
                manage: true,
                key: Some("legacy-key".into()),
                ..Default::default()
            })
            .await
            .unwrap();
            assert!(host.policy_status().await.unwrap().permissions.delete);
        })
    })
    .await;
}

#[tokio::test]
async fn session_policy_edits_are_typed_recoverable_and_excluded_during_stop_or_close_confirmation()
{
    on_session(|session, root| {
        Box::pin(async move {
            session
                .apply(SessionCommand::UpdatePermissions {
                    expected_revision: 1,
                    permissions: SharingPermissions::default(),
                })
                .await;
            let stopped_problem = session.snapshot().problem.unwrap();
            assert!(stopped_problem.action == ProblemAction::Permissions);
            assert_eq!(stopped_problem.reason, ProblemReason::Policy);
            session
                .apply(SessionCommand::StartWithPermissions {
                    root: root.to_owned(),
                    options: StartOptions::default(),
                    permissions: SharingPermissions::default(),
                })
                .await;
            let started = session.snapshot();
            assert!(started.problem.is_none() && started.host.running);
            assert_eq!(started.policy.unwrap().revision, 1);
            let url = started.host.manager_url.unwrap();
            session
                .apply(SessionCommand::UpdatePermissions {
                    expected_revision: 1,
                    permissions: SharingPermissions {
                        upload: true,
                        ..Default::default()
                    },
                })
                .await;
            let enabled = session.snapshot();
            assert_eq!(enabled.policy.as_ref().unwrap().revision, 2);
            assert!(enabled.problem.is_none() && enabled.host.active_settings.unwrap().uploads);
            status(
                &request(
                    &url,
                    "PUT",
                    "/api/v1/content?path=session.txt",
                    "",
                    "session bytes",
                )
                .await,
                201,
            );
            assert_eq!(
                std::fs::read(root.join("session.txt")).unwrap(),
                b"session bytes"
            );
            session.observe().await;
            let receipt = session.snapshot().transfers.records[0].clone();
            let mut subscription = session.transfer_subscription().unwrap();
            subscription.borrow_and_update();

            session
                .apply(SessionCommand::UpdatePermissions {
                    expected_revision: 1,
                    permissions: SharingPermissions::default(),
                })
                .await;
            let stale = session.snapshot();
            assert!(stale.problem.as_ref().unwrap().action == ProblemAction::Permissions);
            assert_eq!(
                stale.problem.as_ref().unwrap().reason,
                ProblemReason::Policy
            );
            assert_eq!(stale.policy.as_ref().unwrap().revision, 2);
            for interrupt in [Interrupt::Stop, Interrupt::Close] {
                session
                    .apply(match interrupt {
                        Interrupt::Stop => SessionCommand::RequestStop,
                        Interrupt::Close => SessionCommand::RequestClose,
                    })
                    .await;
                let pending = session.snapshot();
                session
                    .apply(SessionCommand::UpdatePermissions {
                        expected_revision: 2,
                        permissions: SharingPermissions::default(),
                    })
                    .await;
                session
                    .apply(SessionCommand::StartWithPermissions {
                        root: root.parent().unwrap().to_owned(),
                        options: StartOptions::default(),
                        permissions: SharingPermissions::default(),
                    })
                    .await;
                assert!(session.snapshot() == pending);
                session.apply(SessionCommand::CancelInterrupt).await;
            }
            session
                .apply(SessionCommand::UpdatePermissions {
                    expected_revision: 2,
                    permissions: SharingPermissions {
                        delete: true,
                        ..Default::default()
                    },
                })
                .await;
            assert_eq!(
                session.snapshot().problem.unwrap().reason,
                ProblemReason::Policy
            );
            session
                .apply(SessionCommand::UpdatePermissions {
                    expected_revision: 2,
                    permissions: SharingPermissions::default(),
                })
                .await;
            let accepted = session.snapshot();
            assert!(accepted.problem.is_none());
            assert_eq!(accepted.policy.unwrap().revision, 3);
            assert_eq!(accepted.transfers.records[0], receipt);
            status(
                &request(
                    &url,
                    "PUT",
                    "/api/v1/content?path=blocked.txt",
                    "",
                    "denied",
                )
                .await,
                403,
            );

            // A successful permission edit clears only its own problem, not folder recovery.
            session
                .apply(SessionCommand::SelectRoot(root.join("missing")))
                .await;
            let folder_problem = session.snapshot().problem.unwrap();
            assert!(folder_problem.action == ProblemAction::SelectRoot);
            session
                .apply(SessionCommand::UpdatePermissions {
                    expected_revision: 3,
                    permissions: SharingPermissions {
                        upload: true,
                        ..Default::default()
                    },
                })
                .await;
            assert!(session.snapshot().problem.as_ref() == Some(&folder_problem));
            status(
                &request(
                    &url,
                    "PUT",
                    "/api/v1/content?path=continued.txt",
                    "",
                    "same generation",
                )
                .await,
                201,
            );
            tokio::time::timeout(DEADLINE, subscription.changed())
                .await
                .unwrap()
                .unwrap();
            session.observe().await;
            let continued = session.snapshot();
            assert_eq!(continued.transfers.records.len(), 2);
            assert_eq!(continued.transfers.records[1].id, receipt.id + 1);
            assert_eq!(continued.transfers.records[1].policy_revision, 4);
            assert_eq!(
                std::fs::read(root.join("continued.txt")).unwrap(),
                b"same generation"
            );
        })
    })
    .await;
}

#[tokio::test]
async fn session_live_disable_keeps_the_existing_progress_subscription_and_paused_receipt() {
    let root = tempfile::tempdir().unwrap();
    let host = controller(true);
    host.select_root(root.path().to_owned()).await.unwrap();
    let started = host
        .start_with_permissions_checked(
            StartOptions::default(),
            SharingPermissions {
                upload: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let url = started.manager_url.unwrap();
    let control = host.transfer_control().await.unwrap();
    let mut session = HostSession::new(host);
    let result = AssertUnwindSafe(async {
        session.observe().await;
        let mut changes = session.transfer_subscription().unwrap();
        let (client, receipt) = paused_upload(&url, "session-paused.bin", &control).await;
        changes.borrow_and_update();
        session
            .apply(SessionCommand::UpdatePermissions {
                expected_revision: 1,
                permissions: SharingPermissions::default(),
            })
            .await;
        let updated = session.snapshot();
        assert_eq!(updated.transfers.active, 1);
        assert_eq!(updated.transfers.records[0].id, receipt.id);
        assert_eq!(updated.policy.unwrap().revision, 2);
        status(&finish_upload(client).await, 201);
        tokio::time::timeout(DEADLINE, changes.changed())
            .await
            .unwrap()
            .unwrap();
        session.observe().await;
        let finished = session.snapshot();
        assert_eq!(finished.host.manager_url.as_deref(), Some(url.as_str()));
        assert_eq!(finished.transfers.records[0].policy_revision, 1);
        assert_eq!(
            finished.transfers.records[0].state,
            TransferState::Published
        );
        assert_eq!(finished.transfers.records[0].bytes, 6);
        assert_eq!(
            std::fs::read(root.path().join("session-paused.bin")).unwrap(),
            b"abcdef"
        );
        status(
            &request(
                &url,
                "PUT",
                "/api/v1/content?path=session-denied.bin",
                "",
                "denied",
            )
            .await,
            403,
        );
        assert!(!root.path().join("session-denied.bin").exists());
    })
    .catch_unwind()
    .await;
    session.shutdown().await;
    if let Err(panic) = result {
        std::panic::resume_unwind(panic);
    }
    assert!(session.snapshot().policy.is_none());
}
