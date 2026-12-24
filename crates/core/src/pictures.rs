//! Station pictures from all sources. What comes over the air has priority, and the
//! internet is the last resort. Slides are kept apart, because they mostly show songs.

use crate::state::Image;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Where a station's picture comes from, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PictureSource {
    /// The logo that the station broadcasts.
    Logo,
    /// Chosen by the listener.
    Own,
    /// Found through RadioDNS.
    Online,
}

impl PictureSource {
    const ALL: [Self; 3] = [Self::Logo, Self::Own, Self::Online];

    /// Part of the file name that tells pictures of one station apart.
    fn suffix(self) -> &'static str {
        match self {
            Self::Logo => "",
            Self::Own => ".own",
            Self::Online => ".online",
        }
    }
}

type All = BTreeMap<u32, BTreeMap<PictureSource, Arc<Image>>>;

/// All pictures, kept in a folder with one file each.
pub struct Pictures {
    dir: PathBuf,
    slides: PathBuf,
    all: All,
}

const KINDS: [(&str, &str); 2] = [("png", "image/png"), ("jpg", "image/jpeg")];

impl Pictures {
    /// Reads the pictures in the program's data folder.
    pub fn load(data: &Path) -> Self {
        let (dir, slides) = (data.join("logos"), data.join("slides"));
        let mut all = All::new();
        for file in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let name = file.file_name();
            if let Some((station, source, mime)) = name.to_str().and_then(parse)
                && let Ok(data) = std::fs::read(file.path())
            {
                let image = Arc::new(Image::new(mime, data));
                all.entry(station).or_default().insert(source, image);
            }
        }
        Self { dir, slides, all }
    }

    /// The best picture of each station.
    pub fn best(&self) -> BTreeMap<u32, Arc<Image>> {
        let first = |(id, all): (&u32, &BTreeMap<_, Arc<Image>>)| {
            Some((*id, all.first_key_value()?.1.clone()))
        };
        self.all.iter().filter_map(first).collect()
    }

    /// Where the best picture of each station comes from.
    pub fn sources(&self) -> BTreeMap<u32, PictureSource> {
        let first = |(id, all): (&u32, &BTreeMap<_, _>)| Some((*id, *all.first_key_value()?.0));
        self.all.iter().filter_map(first).collect()
    }

    /// The slide that a station showed last.
    pub fn slide(&self, station: u32) -> Option<Image> {
        KINDS.iter().find_map(|(extension, mime)| {
            let data = std::fs::read(self.slide_file(station, extension)).ok()?;
            Some(Image::new(mime, data))
        })
    }

    pub fn set_slide(&self, station: u32, slide: &Image) {
        // Nothing is lost if this fails: the station will send another one.
        let _ = std::fs::create_dir_all(&self.slides);
        for (extension, mime) in KINDS {
            let file = self.slide_file(station, extension);
            let _ = if slide.mime == mime {
                crate::store::write(&file, &slide.data)
            } else {
                std::fs::remove_file(&file)
            };
        }
    }

    fn slide_file(&self, station: u32, extension: &str) -> PathBuf {
        self.slides.join(format!("{station:04x}.{extension}"))
    }

    pub fn get(&self, station: u32, source: PictureSource) -> Option<&Arc<Image>> {
        self.all.get(&station)?.get(&source)
    }

    /// Adds, replaces or removes a picture. If it cannot be stored, it is still used
    /// until the program ends.
    pub fn set(&mut self, station: u32, source: PictureSource, image: Option<Image>) {
        for (extension, _) in KINDS {
            let _ = std::fs::remove_file(self.file(station, source, extension));
        }
        let pictures = self.all.entry(station).or_default();
        match image {
            Some(image) => {
                pictures.insert(source, Arc::new(image));
                let _ = self.write(station, source);
            }
            None => {
                pictures.remove(&source);
            }
        }
    }

    fn write(&self, station: u32, source: PictureSource) -> io::Result<()> {
        let Some(image) = self.get(station, source) else {
            return Ok(());
        };
        std::fs::create_dir_all(&self.dir)?;
        let kind = KINDS.iter().find(|k| k.1 == image.mime);
        let extension = kind.map_or(KINDS[0].0, |k| k.0);
        crate::store::write(&self.file(station, source, extension), &image.data)
    }

    fn file(&self, station: u32, source: PictureSource, extension: &str) -> PathBuf {
        let suffix = source.suffix();
        self.dir.join(format!("{station:04x}{suffix}.{extension}"))
    }
}

fn parse(name: &str) -> Option<(u32, PictureSource, &'static str)> {
    let (rest, extension) = name.rsplit_once('.')?;
    let mime = KINDS.iter().find(|k| k.0 == extension)?.1;
    let (station, suffix) = rest.split_at(rest.find('.').unwrap_or(rest.len()));
    let source = PictureSource::ALL
        .into_iter()
        .find(|s| s.suffix() == suffix)?;
    Some((u32::from_str_radix(station, 16).ok()?, source, mime))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(n: u8) -> Image {
        Image::new("image/png", vec![n])
    }

    #[test]
    fn broadcast_logos_come_first() {
        let dir = std::env::temp_dir().join(format!("daboxide-pictures-{}", std::process::id()));
        let mut pictures = Pictures::load(&dir);
        let mut previous = None;
        for (n, source) in PictureSource::ALL.into_iter().enumerate().rev() {
            pictures.set(0xD313, source, Some(png(n as u8)));
            assert_eq!(pictures.sources()[&0xD313], source);
            assert_ne!(previous.replace(pictures.best()[&0xD313].id), Some(0));
        }
        // All of them are still there after a restart.
        let mut pictures = Pictures::load(&dir);
        for source in PictureSource::ALL {
            assert_eq!(pictures.sources().get(&0xD313), Some(&source));
            pictures.set(0xD313, source, None);
        }
        assert!(pictures.best().is_empty());
        assert_eq!(std::fs::read_dir(dir.join("logos")).unwrap().count(), 0);
        // Slides never become the picture of a station.
        assert!(pictures.slide(0xD313).is_none());
        pictures.set_slide(0xD313, &png(1));
        pictures.set_slide(0xD313, &Image::new("image/jpeg", vec![2]));
        let pictures = Pictures::load(&dir);
        assert_eq!(pictures.slide(0xD313).unwrap().data, [2]);
        assert!(pictures.best().is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
