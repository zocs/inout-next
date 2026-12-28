use super::*;

#[test]
fn finishing_stage_keeps_a_second_providers_acquired_container_attached() {
    for publish_a in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let destination = Dir::open_ambient_dir(root.path(), cap_std::ambient_authority()).unwrap();
        let protection_a = Arc::new(ProtectedObjects::default());
        let protection_b = Arc::new(ProtectedObjects::default());
        std::fs::write(
            root.path().join("existing.bin"),
            b"original collision winner",
        )
        .unwrap();
        let mut a = Stage::new(&destination, &protection_a).unwrap();
        a.file.as_mut().unwrap().write_all(b"first upload").unwrap();
        if publish_a {
            a.publish("a.bin").unwrap();
        }

        // Force the exact setup window: B has acquired the container capability
        // but has not created its stage. A finishes or is cancelled before B's
        // create/register steps. This uses real capabilities, not production hooks.
        let acquired_b = destination.open_dir_nofollow("INOUTTMP").unwrap();
        drop(a);
        let mut options = OpenOptions::new();
        options
            .write(true)
            .create_new(true)
            .follow(FollowSymlinks::No);
        let b_file = acquired_b
            .open_with("B0000001", &options)
            .expect("A cleanup detached B's acquired container");
        let mut b = Stage {
            dir: acquired_b.try_clone().unwrap(),
            destination: destination.try_clone().unwrap(),
            name: "B0000001".into(),
            _protection: protection_b.register(&acquired_b, &b_file).unwrap(),
            _reservation: None,
            file: Some(b_file),
            published: false,
        };
        b.file
            .as_mut()
            .unwrap()
            .write_all(b"second upload")
            .unwrap();
        b.publish("b.bin").unwrap();
        drop(b);

        let mut colliding = Stage::new(&destination, &protection_b).unwrap();
        colliding
            .file
            .as_mut()
            .unwrap()
            .write_all(b"must not overwrite")
            .unwrap();
        assert_eq!(colliding.publish("existing.bin"), Err(Error::TargetExists));
        drop(colliding);
        if publish_a {
            assert_eq!(
                std::fs::read(root.path().join("a.bin")).unwrap(),
                b"first upload"
            );
        } else {
            assert!(!root.path().join("a.bin").exists());
        }
        assert_eq!(
            std::fs::read(root.path().join("b.bin")).unwrap(),
            b"second upload"
        );
        assert_eq!(
            std::fs::read(root.path().join("existing.bin")).unwrap(),
            b"original collision winner"
        );
        assert_eq!(
            std::fs::read_dir(root.path().join("INOUTTMP"))
                .unwrap()
                .count(),
            0
        );
    }
}

// Hold a real operation-owned disk job at a deterministic boundary. This tests
// reservation/Stage ownership during cancellation, without a production hook or
// a claim that the OS can interrupt an in-flight kernel syscall.
async fn cancel_job_with_reserved_stage(prepare: bool) {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("parent")).unwrap();
    let store = Arc::new(FsStore::new(root.path()).unwrap());
    let (dir, name, reservation) = store
        .write_ancestors
        .reserve_parent(
            &store.root,
            &store.protected,
            &RelativePath::parse("parent/file", false).unwrap(),
        )
        .unwrap();
    let mut stage = Stage::new(&dir, &store.protected).unwrap();
    // Stage owns its own capability. Do not keep a separate test-only handle
    // denying Windows delete sharing after cancellation has cleaned the stage.
    drop(dir);
    stage._reservation = Some(reservation);
    let (entered, ready) = tokio::sync::oneshot::channel();
    let (cancelled, observed_cancel) = tokio::sync::oneshot::channel();
    let (release, wait) = std::sync::mpsc::channel();
    let mut task = tokio::spawn(async move {
        blocking::run(move |cancellation| {
            let _ = entered.send(());
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
            while cancellation.check().is_ok() {
                assert!(
                    std::time::Instant::now() < deadline,
                    "cancelled future did not mark its owned job"
                );
                std::thread::yield_now();
            }
            let _ = cancelled.send(());
            wait.recv_timeout(std::time::Duration::from_secs(3))
                .unwrap();
            if prepare {
                stage.prepare()?;
            } else {
                stage
                    .file
                    .as_mut()
                    .unwrap()
                    .write_all(b"owned bytes")
                    .map_err(io_error)?;
            }
            Ok(stage)
        })
        .await
    });
    ready.await.unwrap();
    task.abort();
    tokio::time::timeout(std::time::Duration::from_secs(3), observed_cancel)
        .await
        .unwrap()
        .unwrap();
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(20), &mut task)
            .await
            .is_err(),
        "future cancellation detached its still-held stage job"
    );
    // Abort must not detach the stage or release its reservation before the
    // actual blocking task has returned and cleaned its unpublished file.
    assert_eq!(
        store
            .remove(&RelativePath::parse("parent", false).unwrap(), true)
            .await,
        Err(Error::Conflict)
    );
    assert!(!root.path().join("parent").join(name).exists());
    release.send(()).unwrap();
    assert!(matches!(task.await, Err(error) if error.is_cancelled()));
    assert_eq!(
        std::fs::read_dir(root.path().join("parent/INOUTTMP"))
            .unwrap()
            .count(),
        0
    );
    store
        .remove(&RelativePath::parse("parent", false).unwrap(), true)
        .await
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancellation_of_owned_write_keeps_ancestor_reserved_until_stage_cleanup() {
    cancel_job_with_reserved_stage(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancellation_of_owned_preparation_keeps_ancestor_reserved_until_stage_cleanup() {
    cancel_job_with_reserved_stage(true).await;
}
