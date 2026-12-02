use share_domain::{Error, RelativePath};
use share_storage::{FileStore, FsStore, Reader};
use std::{
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};
use tokio::io::{AsyncRead, AsyncWriteExt, ReadBuf};

fn path(value: &str) -> RelativePath {
    RelativePath::parse(value, false).unwrap()
}

struct ObservedReader {
    reader: tokio::io::DuplexStream,
    entered: Option<tokio::sync::oneshot::Sender<()>>,
}
impl AsyncRead for ObservedReader {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        if let Some(entered) = self.entered.take() {
            let _ = entered.send(());
        }
        Pin::new(&mut self.reader).poll_read(cx, buffer)
    }
}

async fn pending_upload(
    store: Arc<FsStore>,
    destination: &'static str,
) -> (
    tokio::io::DuplexStream,
    tokio::task::JoinHandle<Result<share_domain::Entry, Error>>,
) {
    let (writer, reader) = tokio::io::duplex(64);
    let (entered, observed) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        let reader: Reader = Box::pin(ObservedReader {
            reader,
            entered: Some(entered),
        });
        store.upload(&path(destination), reader, 100).await
    });
    tokio::time::timeout(std::time::Duration::from_secs(2), observed)
        .await
        .unwrap()
        .unwrap();
    (writer, task)
}

#[cfg(any(
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    target_os = "ios"
))]
#[tokio::test]
async fn active_upload_keeps_all_ancestor_paths_stable_without_blocking_reads_or_siblings() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("parent/child")).unwrap();
    std::fs::create_dir(root.path().join("sibling")).unwrap();
    let store = Arc::new(FsStore::new(root.path()).unwrap());
    let (mut writer, upload) = pending_upload(store.clone(), "parent/child/file").await;
    assert!(matches!(
        store.move_entry(&path("parent"), &path("renamed")).await,
        Err(Error::Conflict)
    ));
    assert!(matches!(
        store
            .move_entry(&path("parent/child"), &path("moved"))
            .await,
        Err(Error::Conflict)
    ));
    assert_eq!(store.list(&path("parent")).await.unwrap().len(), 1);
    store
        .move_entry(&path("sibling"), &path("other"))
        .await
        .unwrap();
    writer.write_all(b"exact bytes").await.unwrap();
    writer.shutdown().await.unwrap();
    let entry = upload.await.unwrap().unwrap();
    assert_eq!(entry.path, "parent/child/file");
    assert_eq!(
        std::fs::read(root.path().join(&entry.path)).unwrap(),
        b"exact bytes"
    );
    store
        .move_entry(&path("parent"), &path("renamed"))
        .await
        .unwrap();
}

#[tokio::test]
async fn active_upload_blocks_recursive_ancestor_removal_and_releases_on_cancellation() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("parent/child")).unwrap();
    let store = Arc::new(FsStore::new(root.path()).unwrap());
    let (_writer, upload) = pending_upload(store.clone(), "parent/child/file").await;
    assert_eq!(
        store.remove(&path("parent"), true).await,
        Err(Error::Conflict)
    );
    upload.abort();
    assert!(upload.await.unwrap_err().is_cancelled());
    assert!(!root.path().join("parent/child/file").exists());
    assert_eq!(
        std::fs::read_dir(root.path().join("parent/child/INOUTTMP"))
            .unwrap()
            .count(),
        0
    );
    store.remove(&path("parent"), true).await.unwrap();
}

#[tokio::test]
async fn completing_one_upload_does_not_release_another_uploads_ancestor() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("parent")).unwrap();
    let store = Arc::new(FsStore::new(root.path()).unwrap());
    let (mut first_writer, first) = pending_upload(store.clone(), "parent/first").await;
    let (_second_writer, second) = pending_upload(store.clone(), "parent/second").await;
    first_writer.write_all(b"saved").await.unwrap();
    first_writer.shutdown().await.unwrap();
    first.await.unwrap().unwrap();
    assert_eq!(
        store.remove(&path("parent"), true).await,
        Err(Error::Conflict)
    );
    second.abort();
    assert!(second.await.unwrap_err().is_cancelled());
    store.remove(&path("parent"), true).await.unwrap();
}

#[tokio::test]
async fn failed_upload_releases_ancestor_reservations_and_cleans_stage() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("parent")).unwrap();
    let store = FsStore::new(root.path()).unwrap();
    assert!(matches!(
        store
            .upload(&path("parent/large"), Box::pin(b"too large".as_slice()), 1)
            .await,
        Err(Error::TooLarge)
    ));
    assert!(!root.path().join("parent/large").exists());
    assert_eq!(
        std::fs::read_dir(root.path().join("parent/INOUTTMP"))
            .unwrap()
            .count(),
        0
    );
    store.remove(&path("parent"), true).await.unwrap();
}
