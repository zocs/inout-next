use std::path::PathBuf;

/// System locations are resolved only by storage, never by an HTTP client.
pub struct CommonFolder {
    pub id: &'static str,
    pub path: PathBuf,
}

pub fn common_folders() -> Vec<CommonFolder> {
    // Android locations come from Environment through its native grant adapter.
    #[cfg(target_os = "android")]
    let candidates: [(&str, Option<PathBuf>); 0] = [];
    #[cfg(not(target_os = "android"))]
    let candidates = [
        ("downloads", dirs::download_dir()),
        ("pictures", dirs::picture_dir()),
        ("documents", dirs::document_dir()),
        ("desktop", dirs::desktop_dir()),
    ];
    candidates
        .into_iter()
        .filter_map(|(id, path)| {
            let path = path?;
            (path.is_absolute() && path.is_dir()).then_some(CommonFolder { id, path })
        })
        .collect()
}
