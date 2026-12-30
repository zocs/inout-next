use share_storage::{FsSelectionBrowser, NativeSelectionBrowser};
#[test]
fn native_picker_pages_real_entries_and_keeps_directory_mode_separate() {
    let root = tempfile::tempdir().unwrap();
    for index in 0..250 {
        std::fs::write(
            root.path().join(format!("file-{index:03}.txt")),
            b"selected",
        )
        .unwrap();
    }
    for name in ["z-folder", "A-folder", "b-folder"] {
        std::fs::create_dir(root.path().join(name)).unwrap();
    }
    std::fs::write(root.path().join(".hidden"), b"hidden").unwrap();
    let first = FsSelectionBrowser.page(root.path(), true, 0).unwrap();
    assert_eq!(first.total, 253);
    assert_eq!(first.entries.len(), 100);
    assert!(first.next);
    assert_eq!(first.entries[0].name, "A-folder");
    assert!(first.entries[..3].iter().all(|entry| entry.directory));
    let last = FsSelectionBrowser.page(root.path(), true, 2).unwrap();
    assert_eq!(last.entries.len(), 53);
    assert!(!last.next);
    let folders = FsSelectionBrowser.page(root.path(), false, 0).unwrap();
    assert_eq!(folders.total, 3);
    assert!(folders.entries.iter().all(|entry| entry.directory));
    assert!(FsSelectionBrowser
        .page(root.path(), true, usize::MAX)
        .is_err());
    assert!(FsSelectionBrowser
        .page(std::path::Path::new("relative"), true, 0)
        .is_err());
}
#[cfg(unix)]
#[test]
fn native_picker_does_not_offer_symlinks_as_files_or_folders() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("private.txt"), b"outside").unwrap();
    std::os::unix::fs::symlink(outside.path(), root.path().join("alias-folder")).unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("private.txt"),
        root.path().join("alias-file"),
    )
    .unwrap();
    assert_eq!(
        FsSelectionBrowser.page(root.path(), true, 0).unwrap().total,
        0
    );
}
