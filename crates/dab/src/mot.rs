//! Multimedia objects such as slideshow images (EN 301 234).

use crate::crc;
use crate::ensemble::Reader;
use std::collections::{BTreeMap, HashMap};

/// Largest object accepted. Slideshow images are limited to 50 kB by the standard.
const MAX_OBJECT: usize = 2 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    Jpeg,
    Png,
}

/// A complete file received over the air.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotObject {
    pub id: u16,
    pub name: String,
    /// Content type and subtype numbers.
    pub content: (u8, u16),
    /// Web address to open when the image is clicked.
    pub link: Option<String>,
    pub data: Vec<u8>,
}

impl MotObject {
    /// The image format, judged by the data itself.
    #[must_use]
    pub fn image_kind(&self) -> Option<ImageKind> {
        match &self.data[..] {
            [0xFF, 0xD8, 0xFF, ..] => Some(ImageKind::Jpeg),
            [0x89, b'P', b'N', b'G', ..] => Some(ImageKind::Png),
            _ => None,
        }
    }
}

#[derive(Default)]
struct Segments {
    parts: BTreeMap<u16, Vec<u8>>,
    count: Option<usize>,
    size: usize,
}

impl Segments {
    fn add(&mut self, index: u16, last: bool, data: &[u8]) {
        if last {
            self.count = Some(usize::from(index) + 1);
        }
        if self.size + data.len() <= MAX_OBJECT && !self.parts.contains_key(&index) {
            self.size += data.len();
            self.parts.insert(index, data.to_vec());
        }
    }

    fn complete(&self) -> Option<Vec<u8>> {
        (self.count == Some(self.parts.len()))
            .then(|| self.parts.values().flatten().copied().collect())
    }
}

#[derive(Default)]
struct Pending {
    header: Segments,
    body: Segments,
}

struct Header {
    size: usize,
    content: (u8, u16),
    name: String,
    link: Option<String>,
}

/// Collects segments into objects, sent either one by one or as a directory of files.
pub struct MotAssembler {
    pending: HashMap<u16, Pending>,
    /// Oldest first, to limit memory.
    order: Vec<u16>,
    directory: (u16, Segments),
    listed: HashMap<u16, Header>,
    /// The last object delivered, which stations repeat for new listeners.
    delivered: Vec<(u16, usize)>,
}

impl MotAssembler {
    pub fn new() -> Self {
        Self {
            pending: HashMap::new(),
            order: Vec::new(),
            directory: (0, Segments::default()),
            listed: HashMap::new(),
            delivered: Vec::new(),
        }
    }

    /// Adds one MSC data group. Returns an object when its last piece arrives.
    pub fn group(&mut self, group: &[u8]) -> Option<MotObject> {
        let head = *group.first()?;
        let end = if head & 0x40 != 0 {
            if !crc::check(group) {
                return None;
            }
            group.len() - 2
        } else {
            group.len()
        };
        let mut r = Reader(&group[..end]);
        r.take(if head & 0x80 != 0 { 4 } else { 2 })?;
        // Images need both a segment number and an object number.
        if head & 0x30 != 0x30 {
            return None;
        }
        let segment = r.u16()?;
        let (last, index) = (segment & 0x8000 != 0, segment & 0x7FFF);
        let access = r.u8()?;
        if access & 0x10 == 0 {
            return None;
        }
        let mut user = Reader(r.take(usize::from(access & 15))?);
        let id = user.u16()?;
        let size = usize::from(r.u16()? & 0x1FFF);
        let data = r.0.get(..size)?;

        match head & 15 {
            3 | 4 => {
                if !self.pending.contains_key(&id) {
                    self.order.push(id);
                    if self.order.len() > 256 {
                        self.pending.remove(&self.order.remove(0));
                    }
                }
                let object = self.pending.entry(id).or_default();
                if head & 15 == 3 {
                    object.header.add(index, last, data);
                } else {
                    object.body.add(index, last, data);
                }
                self.finish(id)
            }
            6 | 7 => {
                if self.directory.0 != id {
                    self.directory = (id, Segments::default());
                }
                self.directory.1.add(index, last, data);
                if let Some(bytes) = self.directory.1.complete() {
                    self.directory.1 = Segments::default();
                    let bytes = if head & 15 == 7 {
                        inflate(&bytes)?
                    } else {
                        bytes
                    };
                    self.read_directory(&bytes);
                }
                None
            }
            _ => None,
        }
    }

    /// Objects that were complete before the directory naming them arrived.
    pub fn take_listed(&mut self) -> Vec<MotObject> {
        let ids: Vec<u16> = self
            .pending
            .iter()
            .filter(|(id, p)| self.listed.contains_key(id) && p.body.count.is_some())
            .map(|(&id, _)| id)
            .collect();
        ids.into_iter().filter_map(|id| self.finish(id)).collect()
    }

    fn finish(&mut self, id: u16) -> Option<MotObject> {
        let object = self.pending.get(&id)?;
        let data = object.body.complete()?;
        let parsed = object.header.complete().and_then(|h| Header::read(&h));
        let header = parsed.as_ref().or_else(|| self.listed.get(&id))?;
        if header.size != data.len() {
            // Pieces of an older object with the same number.
            self.forget(id);
            return None;
        }
        let object = MotObject {
            id,
            name: header.name.clone(),
            content: header.content,
            link: header.link.clone(),
            data,
        };
        self.forget(id);
        let key = (id, object.data.len());
        if self.delivered.contains(&key) {
            return None;
        }
        // A slideshow shows one image at a time, so an earlier one may return later.
        if self.listed.is_empty() {
            self.delivered.clear();
        }
        self.delivered.push(key);
        Some(object)
    }

    fn forget(&mut self, id: u16) {
        self.pending.remove(&id);
        self.order.retain(|&o| o != id);
    }

    fn read_directory(&mut self, bytes: &[u8]) -> Option<()> {
        let mut r = Reader(bytes);
        r.take(4)?;
        let count = r.u16()?;
        r.take(5)?;
        let extension = r.u16()?;
        r.take(extension.into())?;
        let mut listed = HashMap::new();
        for _ in 0..count {
            let id = r.u16()?;
            let len = Header::length(r.0)?;
            listed.insert(id, Header::read(r.take(len)?)?);
        }
        self.listed = listed;
        self.delivered
            .retain(|(id, size)| self.listed.get(id).is_some_and(|h| h.size == *size));
        Some(())
    }
}

impl Header {
    fn length(b: &[u8]) -> Option<usize> {
        let &[_, _, _, a, b, c, ..] = b else {
            return None;
        };
        Some(usize::from(a & 15) << 9 | usize::from(b) << 1 | usize::from(c >> 7))
    }

    fn read(b: &[u8]) -> Option<Self> {
        let len = Self::length(b)?;
        let core = b.get(..7)?;
        let mut header = Self {
            size: (u32::from_be_bytes([core[0], core[1], core[2], core[3]]) >> 4) as usize,
            content: (
                core[5] >> 1 & 63,
                u16::from(core[5] & 1) << 8 | u16::from(core[6]),
            ),
            name: String::new(),
            link: None,
        };
        let mut r = Reader(b.get(7..len)?);
        while let Some(p) = r.u8() {
            let len = match p >> 6 {
                0 => 0,
                1 => 1,
                2 => 4,
                _ => {
                    let n = r.u8()?;
                    if n & 0x80 == 0 {
                        n.into()
                    } else {
                        usize::from(n & 127) << 8 | usize::from(r.u8()?)
                    }
                }
            };
            let value = r.take(len)?;
            match p & 63 {
                0x0C if !value.is_empty() => {
                    header.name = crate::charset::clean(&value[1..], value[0] >> 4);
                }
                0x27 => {
                    let link = String::from_utf8_lossy(value).trim().to_owned();
                    let web = link.starts_with("https://") || link.starts_with("http://");
                    header.link = web.then_some(link);
                }
                _ => {}
            }
        }
        Some(header)
    }
}

/// Unpacks a compressed directory, which holds a gzip stream after a short header.
fn inflate(bytes: &[u8]) -> Option<Vec<u8>> {
    let at = bytes.windows(3).position(|w| w == [0x1F, 0x8B, 8])?;
    let flags = *bytes.get(at + 3)?;
    let mut from = at + 10;
    if flags & 4 != 0 {
        let len = bytes.get(from..from + 2)?;
        from += 2 + usize::from(u16::from_le_bytes([len[0], len[1]]));
    }
    for flag in [8, 16] {
        if flags & flag != 0 {
            from += bytes.get(from..)?.iter().position(|&b| b == 0)? + 1;
        }
    }
    if flags & 2 != 0 {
        from += 2;
    }
    miniz_oxide::inflate::decompress_to_vec_with_limit(bytes.get(from..)?, MAX_OBJECT).ok()
}
