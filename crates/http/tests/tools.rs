use axum::{body::Body, Router};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use share_http::{router_with_store, ServerConfig};
use share_storage::FsStore;
use std::sync::Arc;
use tower::ServiceExt;

async fn request(
    router: &Router,
    method: &str,
    body: &str,
    authorized: bool,
    origin: Option<&str>,
) -> (StatusCode, serde_json::Value) {
    let mut request = Request::builder()
        .method(method)
        .uri("/api/v1/tools/text")
        .header("host", "share.local")
        .header("content-type", "application/json");
    if authorized {
        request = request.header("authorization", "Bearer private-key");
    }
    if let Some(origin) = origin {
        request = request.header("origin", origin);
    }
    let response = router
        .clone()
        .oneshot(request.body(Body::from(body.to_owned())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}
#[tokio::test]
async fn text_sharing_enforces_auth_origin_byte_limits_and_revision_conflicts() {
    let root = tempfile::tempdir().unwrap();
    let mut config = ServerConfig::new(root.path().into(), "127.0.0.1:0".parse().unwrap());
    config.modules = vec!["tools".into()];
    config.key = Some("private-key".into());
    let control = config.tools_control.clone();
    let router = router_with_store(&config, Arc::new(FsStore::new(root.path()).unwrap())).unwrap();
    assert_eq!(
        request(&router, "GET", "", false, None).await.0,
        StatusCode::UNAUTHORIZED
    );
    let text =
        serde_json::json!({"text":"<script>资料</script>","expected_revision":0}).to_string();
    assert_eq!(
        request(&router, "PUT", &text, true, Some("http://attacker.local"))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    let response = request(&router, "PUT", &text, true, Some("http://share.local")).await;
    assert_eq!(response.0, StatusCode::OK);
    assert_eq!(response.1["revision"], 1);
    assert_eq!(
        request(&router, "PUT", &text, true, None).await.0,
        StatusCode::BAD_REQUEST
    );
    let oversized =
        serde_json::json!({"text":"资料".repeat(6000),"expected_revision":1}).to_string();
    assert_eq!(
        request(&router, "PUT", &oversized, true, None).await.0,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(
        request(&router, "GET", "", true, None).await.1["text"],
        "<script>资料</script>"
    );
    assert_eq!(control.snapshot().revision, 1);
    assert!(std::fs::read_dir(root.path()).unwrap().next().is_none());
}
#[tokio::test]
async fn disabled_tools_have_no_read_or_publish_routes() {
    let root = tempfile::tempdir().unwrap();
    let config = ServerConfig::new(root.path().into(), "127.0.0.1:0".parse().unwrap());
    let router = router_with_store(&config, Arc::new(FsStore::new(root.path()).unwrap())).unwrap();
    for method in ["GET", "PUT"] {
        assert_eq!(
            request(&router, method, "{}", true, None).await.0,
            StatusCode::NOT_FOUND
        );
    }
}

#[tokio::test]
async fn stopping_http_clears_retained_text_controls_and_rejects_late_publication() {
    let root = tempfile::tempdir().unwrap();
    let mut config = ServerConfig::new(root.path().into(), "127.0.0.1:0".parse().unwrap());
    config.modules = vec!["tools".into()];
    let retained = config.tools_control.clone();
    let server = share_http::start(config).await.unwrap();
    retained.publish("private text".into(), 0).unwrap();
    server.stop().await.unwrap();
    assert!(retained.snapshot().text.is_empty());
    assert!(retained.publish("late".into(), 0).is_err());
}
