use share_native_slint::preferences::Preferences;
use std::{
    io::{self, Write},
    path::Path,
};

pub fn system_reduce_motion() -> bool {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("defaults")
            .args(["read", "com.apple.universalaccess", "reduceMotion"])
            .output()
            .is_ok_and(|output| output.status.success() && output.stdout.starts_with(b"1"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CloseAction {
    #[default]
    Ask,
    Background,
    Exit,
}
impl CloseAction {
    pub fn load(path: Option<&Path>, legacy_background: bool) -> Self {
        let text = path
            .filter(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() <= 16384))
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_default();
        match text
            .lines()
            .find_map(|line| line.strip_prefix("close_action="))
        {
            Some("background") => Self::Background,
            Some("exit") => Self::Exit,
            Some("ask") => Self::Ask,
            _ if legacy_background => Self::Background,
            _ => Self::Ask,
        }
    }
    #[cfg(not(target_os = "android"))]
    pub fn label(self) -> &'static str {
        match self {
            Self::Ask => "Ask every time",
            Self::Background => "Keep running in background",
            Self::Exit => "Stop and quit",
        }
    }
}

pub fn load_tools(path: Option<&Path>) -> bool {
    let text = path
        .filter(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() <= 16384))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    text.lines()
        .find_map(|line| line.strip_prefix("tools_enabled="))
        .and_then(|value| value.parse::<bool>().ok())
        .unwrap_or(true)
}

pub fn save(
    preferences: &Preferences,
    action: CloseAction,
    tools: bool,
    path: &Path,
) -> io::Result<()> {
    let directory = path
        .parent()
        .ok_or_else(|| io::Error::other("Settings need a directory"))?;
    std::fs::create_dir_all(directory)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(preferences.serialize().as_bytes())?;
    writeln!(file, "tools_enabled={tools}")?;
    writeln!(
        file,
        "close_action={}",
        match action {
            CloseAction::Ask => "ask",
            CloseAction::Background => "background",
            CloseAction::Exit => "exit",
        }
    )?;
    file.flush()?;
    file.into_temp_path().persist(path).map_err(|e| e.error)
}
