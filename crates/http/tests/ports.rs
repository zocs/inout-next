use share_http::{start, start_with_port_fallback, ServerConfig, ServerError};
use std::net::{Ipv4Addr, SocketAddr};
use tokio::net::TcpListener;

static PORT_TESTS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn occupied_range(count: u16) -> (u16, Vec<TcpListener>) {
    for _ in 0..100 {
        let first = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let port = first.local_addr().unwrap().port();
        if port.checked_add(count).is_none() {
            continue;
        }
        let mut listeners = vec![first];
        for offset in 1..=count {
            match TcpListener::bind((Ipv4Addr::LOCALHOST, port + offset)).await {
                Ok(listener) => listeners.push(listener),
                Err(_) => break,
            }
        }
        if listeners.len() == usize::from(count) + 1 {
            return (port, listeners);
        }
    }
    panic!("Could not reserve consecutive local test ports");
}

#[tokio::test]
async fn fallback_binds_the_next_port_without_disturbing_existing_listeners() {
    let _serial = PORT_TESTS.lock().await;
    let root = tempfile::tempdir().unwrap();
    let (port, mut occupied) = occupied_range(2).await;
    occupied.pop(); // The third port is available to the real service.
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    assert!(
        matches!(start(ServerConfig::new(root.path().into(), address)).await,
        Err(ServerError::Io(error)) if error.kind() == std::io::ErrorKind::AddrInUse)
    );
    let server = start_with_port_fallback(ServerConfig::new(root.path().into(), address))
        .await
        .unwrap();
    assert_eq!(server.address().port(), port + 2);
    assert!(TcpListener::bind(address).await.is_err());
    server.stop().await.unwrap();
    assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port + 2))
        .await
        .is_ok());
}

#[tokio::test]
async fn fallback_is_bounded_and_zero_still_uses_os_assignment() {
    let _serial = PORT_TESTS.lock().await;
    let root = tempfile::tempdir().unwrap();
    let (port, _occupied) = occupied_range(19).await;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    assert!(
        matches!(start_with_port_fallback(ServerConfig::new(root.path().into(), address)).await,
        Err(ServerError::Io(error)) if error.kind() == std::io::ErrorKind::AddrInUse)
    );
    let server = start_with_port_fallback(ServerConfig::new(
        root.path().into(),
        SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
    ))
    .await
    .unwrap();
    assert_ne!(server.address().port(), 0);
    server.stop().await.unwrap();
}

#[tokio::test]
async fn fallback_never_wraps_an_occupied_maximum_port_to_zero() {
    let _serial = PORT_TESTS.lock().await;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, u16::MAX));
    // A foreign listener already occupying this port supplies the same real
    // bind failure; it is never altered by this test.
    let _occupied = match TcpListener::bind(address).await {
        Ok(listener) => Some(listener),
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => None,
        Err(error) => panic!("Could not reserve the maximum port: {error}"),
    };
    let root = tempfile::tempdir().unwrap();
    assert!(
        matches!(start_with_port_fallback(ServerConfig::new(root.path().into(), address)).await,
        Err(ServerError::Io(error)) if error.kind() == std::io::ErrorKind::AddrInUse)
    );
}
