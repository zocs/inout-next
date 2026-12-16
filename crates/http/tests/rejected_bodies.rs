use share_http::{start, ServerConfig};
use std::net::{Ipv4Addr, SocketAddr};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

async fn exchange(address: SocketAddr, request: &str) -> String {
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = Vec::new();
    tokio::time::timeout(
        std::time::Duration::from_secs(3),
        stream.read_to_end(&mut response),
    )
    .await
    .expect("Rejected body must not wait for the client to send its declared data")
    .unwrap();
    String::from_utf8(response).unwrap()
}

#[tokio::test]
async fn unread_upload_rejections_announce_closure_and_preserve_the_service() {
    for (key, expected) in [(None, 409), (Some("test-only-access-key".to_owned()), 401)] {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("existing.bin"), "original").unwrap();
        let mut config = ServerConfig::new(
            root.path().into(),
            SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        );
        config.writable = true;
        config.key = key;
        let server = start(config).await.unwrap();
        let address = server.address();
        // Deliberately send headers only: rejecting this request must neither
        // consume a large untrusted body nor leave a reusable connection.
        let response = exchange(address, &format!(
            "PUT /api/v1/content?path=existing.bin HTTP/1.1\r\nHost: {address}\r\nContent-Length: 1048576\r\n\r\n"
        )).await;
        assert!(
            response.starts_with(&format!("HTTP/1.1 {expected} ")),
            "{response}"
        );
        assert!(
            response
                .to_ascii_lowercase()
                .contains("\r\nconnection: close\r\n"),
            "{response}"
        );
        assert_eq!(
            std::fs::read(root.path().join("existing.bin")).unwrap(),
            b"original"
        );
        let next = exchange(
            address,
            &format!("GET /api/v1/status HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"),
        )
        .await;
        assert!(next.starts_with("HTTP/1.1 200 "), "{next}");
        server.stop().await.unwrap();
    }
}
