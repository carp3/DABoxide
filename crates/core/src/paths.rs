//! Where settings are kept.

use std::path::{Path, PathBuf};

/// Folder that makes the app portable when it exists beside the program.
const PORTABLE: &str = "DABoxide-data";

#[derive(Debug, Clone)]
pub struct Paths {
    pub data: PathBuf,
    /// The program that talks to USB sticks.
    pub helper: PathBuf,
}

impl Paths {
    /// Finds the usual places. `DABOXIDE_DATA` and `DABOXIDE_USB` override them.
    #[must_use]
    pub fn find() -> Self {
        let beside = std::env::current_exe()
            .ok()
            .and_then(|p| {
                // Links are followed, but on Windows that gives paths that some parts of
                // the system do not understand.
                if cfg!(windows) {
                    Some(p)
                } else {
                    p.canonicalize().ok()
                }
            })
            .and_then(|p| p.parent().map(Path::to_owned))
            .unwrap_or_default();
        let portable = beside.join(PORTABLE);
        let data = std::env::var_os("DABOXIDE_DATA")
            .map(PathBuf::from)
            .or_else(|| portable.is_dir().then_some(portable))
            .or_else(|| {
                directories::ProjectDirs::from("", "", "DABoxide").map(|d| d.data_dir().to_owned())
            })
            .unwrap_or_else(|| PathBuf::from(PORTABLE));
        let name = format!("daboxide-usb{}", std::env::consts::EXE_SUFFIX);
        let helper =
            std::env::var_os("DABOXIDE_USB").map_or_else(|| beside.join(name), PathBuf::from);
        Self { data, helper }
    }
}
