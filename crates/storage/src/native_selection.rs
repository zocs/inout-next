//! Private native picker enumeration, separate from a guest's shared namespace.
use share_domain::Error;
use std::path::{Path, PathBuf};

pub const SELECTION_PAGE_SIZE: usize = 100;
const MAX_SELECTION_ENTRIES: usize = 100_000;
pub struct SelectionEntry {
    pub name: String,
    pub path: PathBuf,
    pub directory: bool,
}
pub struct SelectionPage {
    pub path: PathBuf,
    pub parent: Option<PathBuf>,
    pub entries: Vec<SelectionEntry>,
    pub total: usize,
    pub page: usize,
    pub next: bool,
}
pub trait NativeSelectionBrowser {
    fn page(&self, path: &Path, include_files: bool, page: usize) -> Result<SelectionPage, Error>;
}
/// Ambient access is admitted only by the native host after platform grants.
pub struct FsSelectionBrowser;
impl NativeSelectionBrowser for FsSelectionBrowser {
    fn page(&self, path: &Path, include_files: bool, page: usize) -> Result<SelectionPage, Error> {
        let offset = page
            .checked_mul(SELECTION_PAGE_SIZE)
            .ok_or(Error::InvalidPath)?;
        if !path.is_absolute() || path.as_os_str().len() > 4096 {
            return Err(Error::InvalidPath);
        }
        let path = std::fs::canonicalize(path).map_err(crate::io_error)?;
        let mut entries = Vec::new();
        let mut scanned = 0;
        for entry in std::fs::read_dir(&path).map_err(crate::io_error)? {
            scanned += 1;
            if scanned > MAX_SELECTION_ENTRIES {
                return Err(Error::TooLarge);
            }
            let entry = entry.map_err(crate::io_error)?;
            let kind = entry.file_type().map_err(crate::io_error)?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if name.starts_with('.') || kind.is_symlink() || !(kind.is_dir() || include_files && kind.is_file()) {
                continue;
            }
            entries.push(SelectionEntry {
                name: name.to_owned(),
                path: path.join(name),
                directory: kind.is_dir(),
            });
        }
        entries.sort_by(|left, right| {
            right
                .directory
                .cmp(&left.directory)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
                .then_with(|| left.name.cmp(&right.name))
        });
        let total = entries.len();
        if offset > total {
            return Err(Error::InvalidPath);
        }
        let entries = entries
            .into_iter()
            .skip(offset)
            .take(SELECTION_PAGE_SIZE)
            .collect();
        Ok(SelectionPage {
            parent: path.parent().map(Path::to_path_buf),
            path,
            entries,
            total,
            page,
            next: total.saturating_sub(offset) > SELECTION_PAGE_SIZE,
        })
    }
}
