//! Remembers stations, favourites and settings between runs.

use crate::state::{Image, Preferences, StationInfo};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub preferences: Preferences,
    pub stations: Vec<StationInfo>,
    pub favourites: Vec<u32>,
    /// The stations played last, newest first.
    pub recent: Vec<u32>,
    pub station: Option<u32>,
    pub volume: u8,
    pub muted: bool,
    /// Best tuner gain by channel, in tenths of a dB.
    pub gains: BTreeMap<String, i32>,
    /// When stations were last looked up online without success, in seconds since 1970.
    pub lookups: BTreeMap<u32, u64>,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            preferences: Preferences::default(),
            stations: Vec::new(),
            favourites: Vec::new(),
            recent: Vec::new(),
            station: None,
            volume: 75,
            muted: false,
            gains: BTreeMap::new(),
            lookups: BTreeMap::new(),
        }
    }
}

pub struct Store {
    dir: PathBuf,
    written: Option<Saved>,
}

impl Store {
    pub fn open(dir: &Path) -> (Self, Saved) {
        let file = dir.join("settings.json");
        let saved = match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|_| {
                // Keep a damaged file for rescue instead of overwriting it.
                let _ = std::fs::rename(&file, dir.join("settings.damaged.json"));
                Saved::default()
            }),
            Err(_) => Saved::default(),
        };
        (
            Self {
                dir: dir.to_owned(),
                written: Some(saved.clone()),
            },
            saved,
        )
    }

    /// Writes the settings if they changed, without ever leaving a half-written file.
    pub fn save(&mut self, saved: &Saved) -> io::Result<()> {
        if self.written.as_ref() == Some(saved) {
            return Ok(());
        }
        std::fs::create_dir_all(&self.dir)?;
        write(
            &self.dir.join("settings.json"),
            &serde_json::to_vec_pretty(saved)?,
        )?;
        self.written = Some(saved.clone());
        Ok(())
    }
}

pub fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, data)?;
    #[cfg(unix)]
    {
        // The settings can contain the web server's password.
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(&temporary, path)
}

impl Image {
    #[must_use]
    pub fn new(mime: &'static str, data: Vec<u8>) -> Self {
        // FNV-1a: only used to notice changes.
        let id = data.iter().fold(0xCBF2_9CE4_8422_2325, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3)
        });
        Self { id, mime, data }
    }

    /// Accepts the content of a PNG or JPEG file of reasonable size.
    #[must_use]
    pub fn from_file(data: Vec<u8>) -> Option<Self> {
        const MOST: usize = 4 << 20;
        let mime = match data {
            _ if data.len() > MOST => return None,
            _ if data.starts_with(b"\x89PNG\r\n\x1a\n") => "image/png",
            _ if data.starts_with(&[0xFF, 0xD8, 0xFF]) => "image/jpeg",
            _ => return None,
        };
        Some(Self::new(mime, data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_and_survives_damage() {
        let dir = std::env::temp_dir().join(format!("daboxide-store-{}", std::process::id()));
        let (mut store, mut saved) = Store::open(&dir);
        assert_eq!(saved, Saved::default());
        saved.favourites.push(0xD313);
        saved.preferences.web.port = 9000;
        store.save(&saved).unwrap();
        assert_eq!(Store::open(&dir).1, saved);
        // Settings from an older version lack some fields.
        std::fs::write(dir.join("settings.json"), r#"{"volume": 20}"#).unwrap();
        assert_eq!(
            Store::open(&dir).1,
            Saved {
                volume: 20,
                ..Saved::default()
            }
        );
        std::fs::write(dir.join("settings.json"), "{ not json").unwrap();
        assert_eq!(Store::open(&dir).1, Saved::default());
        assert!(dir.join("settings.damaged.json").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
