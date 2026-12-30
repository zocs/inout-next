use share_host::{HostController, StartOptions};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn request(port: u16, method: &str, path: &str, headers: &str, body: &str) -> String {
    let mut socket = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap();
    socket.write_all(format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: {}\r\n{headers}\r\n{body}",body.len()).as_bytes()).await.unwrap();
    let mut response = String::new();
    socket.read_to_string(&mut response).await.unwrap();
    response
}
#[tokio::test]
async fn separate_tools_listener_shares_cookie_authority_and_shuts_down_with_files() {
    let root = tempfile::tempdir().unwrap();
    let bundle = share_http::WebBundle::from_snapshot(vec![share_storage::WebAsset {
        path: "index.html".into(),
        bytes: b"<!doctype html><title>inout</title>".to_vec(),
    }])
    .unwrap();
    let host = HostController::new_embedded(bundle);
    host.select_root(root.path().into()).await.unwrap();
    let status = host
        .start(StartOptions {
            port: 0,
            tools: true,
            tools_port: Some(0),
            key: Some("test-private-key".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    let files = status.active_settings.as_ref().unwrap().port;
    let tools = status.active_settings.as_ref().unwrap().tools_port.unwrap();
    assert_ne!(files, tools);
    let body = r#"{"key":"test-private-key"}"#;
    let login = request(
        files,
        "POST",
        "/api/v1/session",
        "Content-Type: application/json\r\n",
        body,
    )
    .await;
    assert!(login.starts_with("HTTP/1.1 204"));
    let cookie = login
        .lines()
        .find_map(|line| line.strip_prefix("set-cookie: "))
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let headers = format!("Cookie: {cookie}\r\nContent-Type: application/json\r\nOrigin: http://127.0.0.1:{tools}\r\n");
    let response = request(
        tools,
        "PUT",
        "/api/v1/tools/text",
        &headers,
        r#"{"text":"shared","expected_revision":0}"#,
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert_eq!(host.shared_text().await.unwrap().text, "shared");
    assert!(request(
        tools,
        "GET",
        "/api/v1/content?path=private.txt",
        &headers,
        ""
    )
    .await
    .starts_with("HTTP/1.1 404"));
    let logout = request(
        files,
        "DELETE",
        "/api/v1/session",
        &format!("Cookie: {cookie}\r\nOrigin: http://127.0.0.1:{files}\r\n"),
        "",
    )
    .await;
    assert!(logout.starts_with("HTTP/1.1 204"));
    assert!(request(tools, "GET", "/api/v1/tools/text", &headers, "")
        .await
        .starts_with("HTTP/1.1 401"));
    host.stop().await.unwrap();
    assert!(host.shared_text().await.is_err());
    for port in [files, tools] {
        assert!(tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_err());
    }
}
