use crate::{FileStore, FsStore, OpenFile, Reader, WebAsset};
use async_trait::async_trait;
use share_domain::{Entry, Error, RelativePath};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// A read-only flat namespace. Selecting a file never publishes its siblings.
pub struct SelectedFilesStore(BTreeMap<String, FsStore>);
impl SelectedFilesStore {
    pub fn new(files: &[PathBuf]) -> Result<Self, Error> {
        if files.is_empty() || files.len() > 512 {
            return Err(Error::Conflict);
        }
        let mut entries = BTreeMap::new();
        for file in files {
            if !std::fs::symlink_metadata(file)
                .map_err(|_| Error::NotFound)?
                .is_file()
            {
                return Err(Error::InvalidPath);
            }
            let parent = file.parent().ok_or(Error::InvalidPath)?;
            let name = file
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or(Error::InvalidPath)?;
            RelativePath::parse(name, false)?;
            if entries
                .insert(name.to_owned(), FsStore::new(parent)?)
                .is_some()
            {
                return Err(Error::Conflict);
            }
        }
        Ok(Self(entries))
    }
    pub fn names(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }
}
#[async_trait]
impl FileStore for SelectedFilesStore {
    fn web_assets(&self, web: &Path) -> Result<Vec<WebAsset>, Error> {
        // Conservatively prove isolation against every selected file's provider.
        let mut assets = None;
        let mut checked = std::collections::BTreeSet::new();
        for store in self.0.values() {
            if checked.insert(&store.root_path) {
                assets = Some(store.web_assets(web)?);
            }
        }
        assets.ok_or(Error::NotFound)
    }
    async fn list(&self, path: &RelativePath) -> Result<Vec<Entry>, Error> {
        if !path.as_str().is_empty() {
            return Err(Error::NotFound);
        }
        let mut result = Vec::new();
        for (name, store) in &self.0 {
            result.push(
                store
                    .open(&RelativePath::parse(name, false)?, 0)
                    .await?
                    .entry,
            );
        }
        Ok(result)
    }
    async fn open(&self, path: &RelativePath, offset: u64) -> Result<OpenFile, Error> {
        self.0
            .get(path.as_str())
            .ok_or(Error::NotFound)?
            .open(path, offset)
            .await
    }
    async fn upload(&self, _: &RelativePath, _: Reader, _: u64) -> Result<Entry, Error> {
        Err(Error::Forbidden)
    }
    async fn mkdir(&self, _: &RelativePath) -> Result<Entry, Error> {
        Err(Error::Forbidden)
    }
    async fn move_entry(&self, _: &RelativePath, _: &RelativePath) -> Result<Entry, Error> {
        Err(Error::Forbidden)
    }
    async fn copy(&self, _: &RelativePath, _: &RelativePath) -> Result<Entry, Error> {
        Err(Error::Forbidden)
    }
    async fn remove(&self, _: &RelativePath, _: bool) -> Result<(), Error> {
        Err(Error::Forbidden)
    }
}
