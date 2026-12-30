use std::{
    io::{Read, Write},
    path::PathBuf,
};

/// A per-user setting, separate from publicly shared storage.
pub struct BackgroundPreference(PathBuf);
impl BackgroundPreference {
    pub fn new(directory: PathBuf) -> Self {
        Self(directory.join("background-mode.txt"))
    }
    pub fn load(&self) -> bool {
        let Ok(metadata) = std::fs::symlink_metadata(&self.0) else {
            return false;
        };
        if !metadata.is_file() || metadata.len() > 16 {
            return false;
        }
        let Ok(file) = std::fs::File::open(&self.0) else {
            return false;
        };
        let mut value = String::new();
        file.take(17).read_to_string(&mut value).is_ok() && value == "background"
    }
    pub fn save(&self, enabled: bool) -> std::io::Result<()> {
        std::fs::create_dir_all(self.0.parent().expect("settings directory"))?;
        let temporary = self
            .0
            .with_extension(format!("{}.tmp", rand::random::<u64>()));
        let result = (|| {
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&temporary)?;
            file.write_all(if enabled {
                b"background"
            } else {
                b"foreground"
            })?;
            drop(file);
            std::fs::rename(&temporary, &self.0)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temporary);
        }
        result
    }
}
