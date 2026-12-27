use std::path::{Path, PathBuf};

/// Local native selection preference, never part of the shared HTTP namespace.
pub struct FolderPreference {
    file: PathBuf,
}
impl FolderPreference {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            file: directory.join("last-folder.txt"),
        }
    }
    pub fn load(&self) -> Option<PathBuf> {
        use std::io::Read;
        let metadata = std::fs::symlink_metadata(&self.file).ok()?;
        if !metadata.is_file() || metadata.len() > 16_384 {
            return None;
        }
        let file = std::fs::File::open(&self.file).ok()?;
        let mut text = String::new();
        file.take(16_385).read_to_string(&mut text).ok()?;
        if text.is_empty() || text.len() > 16_384 {
            return None;
        }
        let path = PathBuf::from(text);
        path.is_absolute().then_some(path)
    }
    pub fn save(&self, folder: &Path) -> std::io::Result<()> {
        let text = folder
            .to_str()
            .ok_or_else(|| std::io::Error::other("Unsupported folder encoding"))?;
        if text.len() > 16_384 {
            return Err(std::io::Error::other("Folder path is too long"));
        }
        std::fs::create_dir_all(self.file.parent().expect("preference directory"))?;
        use std::io::Write;
        let temporary = self
            .file
            .with_extension(format!("{}.tmp", rand::random::<u64>()));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let result = (|| {
            let mut file = options.open(&temporary)?;
            file.write_all(text.as_bytes())?;
            drop(file);
            std::fs::rename(&temporary, &self.file)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temporary);
        }
        result
    }
}
