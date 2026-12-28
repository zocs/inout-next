//! Controlled Linux disk-latency regressions. Run with the companion script;
//! default suites leave these ignored because they need syscall instrumentation.
#![cfg(target_os = "linux")]

use serde_json::json;
use share_domain::RelativePath;
use share_http::{start_with_store, RunningServer, ServerConfig};
use share_storage::{FileStore, FsStore, Reader};
use std::{
    path::PathBuf,
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const PAYLOAD: &[u8] = &[b'x'; 128 * 1024];

fn path(value: &str) -> RelativePath {
    RelativePath::parse(value, false).unwrap()
}

struct Fixture {
    gate: PathBuf,
    root: PathBuf,
    store: Arc<FsStore>,
    server: RunningServer,
}

impl Fixture {
    async fn new(mode: &str) -> Self {
        let gate = PathBuf::from(
            std::env::var("INOUT_TEST_STORAGE_GATE")
                .expect("run scripts/test_storage_runtime.py with a fresh output directory"),
        );
        assert_eq!(std::env::var("INOUT_TEST_STORAGE_MODE").unwrap(), mode);
        assert!(gate.is_absolute());
        let root = gate.join("share");
        let store = Arc::new(FsStore::new(&root).unwrap());
        let mut config = ServerConfig::new(root.clone(), "127.0.0.1:0".parse().unwrap());
        config.key = Some("storage-test-key".into());
        config.writable = true;
        let server = start_with_store(config, store.clone()).await.unwrap();
        Self {
            gate,
            root,
            store,
            server,
        }
    }

    fn record(&self, name: &str, value: serde_json::Value) {
        std::fs::write(self.gate.join(format!("{name}.json")), value.to_string()).unwrap();
    }

    fn wait_for_gates(&self, count: usize) {
        let started = Instant::now();
        while !(1..=count).all(|slot| self.gate.join(format!("entered-{slot}")).is_file()) {
            assert!(
                started.elapsed() < Duration::from_secs(3),
                "the controlled syscall gate did not observe the expected real stage operations"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn wait_for_directory_gates(&self) {
        let trace = PathBuf::from(std::env::var("INOUT_TEST_STORAGE_TRACE").unwrap());
        let started = Instant::now();
        loop {
            let text = std::fs::read_to_string(&trace).unwrap_or_default();
            if ["listing-a", "listing-b"]
                .iter()
                .all(|directory| text.contains(&format!("/share/{directory}>")))
            {
                break;
            }
            assert!(
                started.elapsed() < Duration::from_secs(3),
                "strace must observe both directory syscalls before the heartbeat"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        self.record("directory-gates-observed", json!({"listings":2}));
    }

    async fn heartbeat(&self) {
        let started = Instant::now();
        let result = tokio::time::timeout(Duration::from_millis(400), async {
            let mut stream = tokio::net::TcpStream::connect(self.server.address())
                .await
                .unwrap();
            stream
                .write_all(
                    b"GET /api/v1/status HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
                )
                .await
                .unwrap();
            let mut bytes = Vec::new();
            stream.read_to_end(&mut bytes).await.unwrap();
            bytes
        })
        .await;
        self.record(
            "heartbeat",
            json!({"completed":result.is_ok(),"elapsed_ms":started.elapsed().as_millis()}),
        );
        let bytes =
            result.expect("a status request must complete while two disk operations remain held");
        assert!(
            bytes.starts_with(b"HTTP/1.1 200 "),
            "unexpected status response"
        );
        assert!(started.elapsed() < Duration::from_millis(400));
    }

    fn release(&self) {
        std::fs::write(
            self.gate.join("release-request"),
            b"release after assertions",
        )
        .unwrap();
    }

    async fn finish(self) {
        let address = self.server.address();
        self.server.stop().await.unwrap();
        let rebound = tokio::net::TcpListener::bind(address).await.unwrap();
        drop(rebound);
        std::fs::write(self.gate.join("listener-released"), b"yes").unwrap();
    }
}

async fn concurrent_upload_heartbeat(mode: &str) {
    let fixture = Fixture::new(mode).await;
    let first_store = fixture.store.clone();
    let first = tokio::spawn(async move {
        first_store
            .upload(&path("a/first.bin"), Box::pin(PAYLOAD) as Reader, 200_000)
            .await
    });
    let second_store = fixture.store.clone();
    let second = tokio::spawn(async move {
        second_store
            .upload(&path("b/second.bin"), Box::pin(PAYLOAD) as Reader, 200_000)
            .await
    });
    fixture.wait_for_gates(2);
    fixture.heartbeat().await;
    assert!(!first.is_finished() && !second.is_finished());
    fixture.record("inflight", json!({"first":true,"second":true}));
    fixture.release();
    for (task, target) in [(first, "a/first.bin"), (second, "b/second.bin")] {
        let entry = task.await.unwrap().unwrap();
        assert_eq!(entry.size, Some(131_072));
        assert_eq!(std::fs::read(fixture.root.join(target)).unwrap(), PAYLOAD);
    }
    for directory in ["a", "b"] {
        assert_eq!(
            std::fs::read_dir(fixture.root.join(directory).join("INOUTTMP"))
                .unwrap()
                .count(),
            0
        );
    }
    fixture.record(
        "accepted",
        json!({"published_files":2,"bytes_each":131072,"empty_stages":true}),
    );
    fixture.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the controlled Linux storage-delay fixture"]
async fn slow_upload_writes_keep_two_workers_available() {
    concurrent_upload_heartbeat("write").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the controlled Linux storage-delay fixture"]
async fn slow_upload_fsync_keeps_two_workers_available() {
    concurrent_upload_heartbeat("fsync").await;
}

async fn cancel_during_disk_operation(mode: &str) {
    let fixture = Fixture::new(mode).await;
    let store = fixture.store.clone();
    let task = tokio::spawn(async move {
        store
            .upload(
                &path("a/cancelled.bin"),
                Box::pin(PAYLOAD) as Reader,
                200_000,
            )
            .await
    });
    fixture.wait_for_gates(1);
    assert!(!fixture.root.join("a/cancelled.bin").exists());
    task.abort();
    fixture.record(
        "cancel-issued",
        json!({"kind":"caller_task_abort","held_operation":mode}),
    );
    fixture.heartbeat().await;
    fixture.release();
    let result = task.await;
    let target_absent = !fixture.root.join("a/cancelled.bin").exists();
    let stages = std::fs::read_dir(fixture.root.join("a/INOUTTMP"))
        .unwrap()
        .count();
    fixture.record(
        "cancellation",
        json!({"target_absent":target_absent,"stage_files":stages,"task_cancelled":result.as_ref().is_err_and(|error|error.is_cancelled())}),
    );
    assert!(
        target_absent,
        "cancellation during disk I/O must not publish the upload"
    );
    assert_eq!(
        stages, 0,
        "future drop must finish unpublished stage cleanup"
    );
    assert!(result.unwrap_err().is_cancelled());
    fixture.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the controlled Linux storage-delay fixture"]
async fn cancellation_during_write_cleans_stage_before_the_future_ends() {
    cancel_during_disk_operation("write").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the controlled Linux storage-delay fixture"]
async fn cancellation_during_fsync_cleans_stage_before_the_future_ends() {
    cancel_during_disk_operation("fsync").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires controlled getdents64 latency through strace"]
async fn large_listings_keep_two_workers_available() {
    let fixture = Fixture::new("list").await;
    let (started, ready) = mpsc::channel();
    let mut tasks = Vec::new();
    for directory in ["listing-a", "listing-b"] {
        let store = fixture.store.clone();
        let started = started.clone();
        tasks.push(tokio::spawn(async move {
            started.send(()).unwrap();
            store.list(&path(directory)).await
        }));
    }
    for _ in 0..2 {
        ready.recv_timeout(Duration::from_secs(3)).unwrap();
    }
    fixture.wait_for_directory_gates();
    fixture.heartbeat().await;
    assert!(tasks.iter().all(|task| !task.is_finished()));
    fixture.record("inflight", json!({"listings":2}));
    for task in tasks {
        let entries = task.await.unwrap().unwrap();
        assert_eq!(entries.len(), 4096);
        assert_eq!(entries[0].name, "file-00000");
        assert_eq!(entries[4095].name, "file-04095");
        assert!(entries.iter().all(|entry| entry.size == Some(7)));
    }
    fixture.record(
        "accepted",
        json!({"listing_entries_each":4096,"sorted":true}),
    );
    fixture.finish().await;
}
