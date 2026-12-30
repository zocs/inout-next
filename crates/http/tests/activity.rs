use share_http::{start, ServerConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::test]
async fn access_history_observes_real_peers_and_rejections_without_recording_credentials() {
    let root = tempfile::tempdir().unwrap();
    let mut config = ServerConfig::new(root.path().into(), "127.0.0.1:0".parse().unwrap());
    config.key = Some("a-private-credential".into());
    let history = config.access_control.clone();
    let server = start(config).await.unwrap();
    let mut stream = tokio::net::TcpStream::connect(server.address())
        .await
        .unwrap();
    stream.write_all(b"GET /api/v1/entries?path=private-name&key=secret-in-query HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    assert!(response.starts_with("HTTP/1.1 401"));
    let records = history.snapshot();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].peer.as_deref(), Some("127.0.0.1"));
    assert_eq!(records[0].route, "/api/v1/entries");
    assert_eq!(records[0].status, 401);
    let serialized = serde_json::to_string(&records).unwrap();
    assert!(!serialized.contains("secret") && !serialized.contains("private"));
    server.stop().await.unwrap();
    assert_eq!(history.snapshot(), records);
}
