use share_domain::{Error, RelativePath};
use share_storage::{FileStore, SelectedFilesStore};
use tokio::io::AsyncReadExt;

#[tokio::test]
async fn selected_files_are_read_only_and_never_expose_siblings_or_other_directories() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("selected.txt"), "selected bytes").unwrap();
    std::fs::write(root.path().join("private.txt"), "private bytes").unwrap();
    let store = SelectedFilesStore::new(&[root.path().join("selected.txt")]).unwrap();
    let entries = store
        .list(&RelativePath::parse("", true).unwrap())
        .await
        .unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "selected.txt");
    let selected = RelativePath::parse("selected.txt", false).unwrap();
    let mut opened = store.open(&selected, 9).await.unwrap();
    let mut bytes = String::new();
    opened.reader.read_to_string(&mut bytes).await.unwrap();
    assert_eq!(bytes, "bytes");
    assert!(matches!(
        store
            .open(&RelativePath::parse("private.txt", false).unwrap(), 0)
            .await,
        Err(Error::NotFound)
    ));
    assert!(matches!(store.list(&selected).await, Err(Error::NotFound)));
    assert!(matches!(
        store.remove(&selected, false).await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        store.mkdir(&selected).await,
        Err(Error::Forbidden)
    ));
    assert!(root.path().join("private.txt").is_file());
}

#[test]
fn duplicate_names_and_symlinks_cannot_expand_a_selection() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("other")).unwrap();
    std::fs::write(root.path().join("same.txt"), "one").unwrap();
    std::fs::write(root.path().join("other/same.txt"), "two").unwrap();
    assert!(matches!(
        SelectedFilesStore::new(&[
            root.path().join("same.txt"),
            root.path().join("other/same.txt")
        ]),
        Err(Error::Conflict)
    ));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.path().join("same.txt"), root.path().join("link.txt"))
            .unwrap();
        assert!(matches!(
            SelectedFilesStore::new(&[root.path().join("link.txt")]),
            Err(Error::InvalidPath)
        ));
    }
}
