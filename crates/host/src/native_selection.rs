//! Native host-only selection contract. No HTTP route exposes ambient browsing.
use serde::Serialize;
use share_storage::{FsSelectionBrowser, NativeSelectionBrowser};
use std::path::Path;
#[derive(Serialize)]
pub struct NativeSelectionEntry {
    pub name: String,
    pub path: String,
    pub directory: bool,
}
#[derive(Serialize)]
pub struct NativeSelectionPage {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<NativeSelectionEntry>,
    pub total: usize,
    pub page: usize,
    pub next: bool,
}
pub fn native_selection_page(
    path: &Path,
    include_files: bool,
    page: usize,
) -> Result<NativeSelectionPage, share_domain::Error> {
    let listing = FsSelectionBrowser.page(path, include_files, page)?;
    Ok(NativeSelectionPage {
        path: listing.path.to_string_lossy().into_owned(),
        parent: listing
            .parent
            .map(|path| path.to_string_lossy().into_owned()),
        entries: listing
            .entries
            .into_iter()
            .map(|entry| NativeSelectionEntry {
                name: entry.name,
                path: entry.path.to_string_lossy().into_owned(),
                directory: entry.directory,
            })
            .collect(),
        total: listing.total,
        page: listing.page,
        next: listing.next,
    })
}
