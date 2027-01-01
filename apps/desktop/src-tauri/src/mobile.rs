use crate::{resolve_web_dir, HostController};
use std::path::Path;

/// APK resources are prepared by MainActivity before Tauri starts this host.
#[cfg(any(target_os = "android", test))]
pub(crate) fn initialize_private_host(data_dir: &Path) -> Result<HostController, String> {
    let resources = data_dir.join("files/runtime-assets");
    let web = resolve_web_dir(&resources, None)?;
    let shared = data_dir.join("files/shared");
    std::fs::create_dir_all(&shared).map_err(|_| "App storage could not be prepared")?;
    let host = HostController::new_android_private(web, shared)?
        .with_folder_preference(data_dir.join("files/settings"));
    Ok(host)
}

/// iOS serves immutable resources from its bundle and keeps user files in the
/// app's private Application Support directory. No document grant is implied.
#[cfg(test)]
pub(crate) fn initialize_ios_host(
    resources: &Path,
    data_dir: &Path,
) -> Result<HostController, String> {
    let web = resolve_web_dir(resources, None)?;
    let shared = data_dir.join("shared");
    std::fs::create_dir_all(&shared).map_err(|_| "App storage could not be prepared")?;
    HostController::new_app_private(web, shared)
}

#[cfg(any(target_os = "ios", test))]
pub(crate) fn initialize_ios_embedded_host(
    bundle: share_http::WebBundle,
    data_dir: &Path,
) -> Result<HostController, String> {
    let shared = data_dir.join("shared");
    std::fs::create_dir_all(&shared).map_err(|_| "App storage could not be prepared")?;
    HostController::new_app_private_embedded(bundle, shared)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn ios_embedded_resources_start_without_ambient_bundle_access() {
        let temporary = tempfile::tempdir().unwrap();
        let bundle = share_http::WebBundle::from_static(&[(
            "index.html",
            b"<!doctype html><title>iOS</title>",
        )])
        .unwrap();
        let host = initialize_ios_embedded_host(bundle, temporary.path()).unwrap();
        assert!(host.capabilities().foreground_only);
        let state = host
            .start(crate::StartOptions {
                port: 0,
                ..Default::default()
            })
            .await
            .unwrap();
        assert!(state.running);
        host.stop().await.unwrap();
    }

    #[tokio::test]
    async fn ios_bundle_and_private_data_stay_separate_across_host_recreation() {
        let temporary = tempfile::tempdir().unwrap();
        let resources = temporary.path().join("bundle");
        let data = temporary.path().join("Application Support");
        assert!(initialize_ios_host(&resources, &data).is_err());
        assert!(!data.exists());
        let web = resources.join("web");
        std::fs::create_dir_all(web.join("_next")).unwrap();
        std::fs::write(web.join("index.html"), "<!doctype html><title>iOS</title>").unwrap();
        let host = initialize_ios_host(&resources, &data).unwrap();
        let status = host.status().await;
        assert!(status.capabilities.foreground_only);
        assert!(!status.capabilities.choose_folder);
        assert!(!status.capabilities.open_manager);
        assert!(!status.running);
        std::fs::write(data.join("shared/retained.txt"), "保留檔案").unwrap();
        drop(host);
        let host = initialize_ios_host(&resources, &data).unwrap();
        assert!(!host.status().await.running);
        assert_eq!(
            std::fs::read_to_string(data.join("shared/retained.txt")).unwrap(),
            "保留檔案"
        );
        assert!(!web.starts_with(data.join("shared")));
    }

    #[tokio::test]
    async fn android_layout_requires_packaged_resources_and_shares_only_the_private_sibling() {
        let temporary = tempfile::tempdir().unwrap();
        assert!(initialize_private_host(temporary.path()).is_err());
        assert!(!temporary.path().join("files/shared").exists());
        let web = temporary.path().join("files/runtime-assets/web");
        std::fs::create_dir_all(web.join("_next")).unwrap();
        std::fs::write(
            web.join("index.html"),
            "<!doctype html><title>APK resources</title>",
        )
        .unwrap();
        let host = initialize_private_host(temporary.path()).unwrap();
        let shared = temporary
            .path()
            .join("files/shared")
            .canonicalize()
            .unwrap();
        assert_eq!(host.status().await.root.as_deref(), shared.to_str());
        assert!(host.capabilities().choose_folder);
        assert!(!host.capabilities().open_manager);
        assert!(!host.capabilities().foreground_only);
        assert!(host.capabilities().background_sharing);
        assert!(!web.starts_with(&shared) && !shared.starts_with(&web));
    }
}
