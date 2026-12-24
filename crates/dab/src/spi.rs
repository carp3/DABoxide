//! Service and programme information: which image is which station's logo (TS 102 371).

use crate::ensemble::Reader;
use std::collections::BTreeMap;

/// A logo announced for a station: the file to look for and its size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogoRef {
    pub file: String,
    pub width: u16,
    pub height: u16,
}

const ELEMENT_SERVICE_INFORMATION: u8 = 0x03;
const ELEMENT_MEDIA: u8 = 0x13;
const ELEMENT_ENSEMBLE: u8 = 0x26;
const ELEMENT_SERVICE: u8 = 0x28;
const ELEMENT_BEARER: u8 = 0x29;
const ELEMENT_MULTIMEDIA: u8 = 0x2B;

/// One element or attribute: a tag, a length and content.
fn element<'a>(r: &mut Reader<'a>) -> Option<(u8, &'a [u8])> {
    let tag = r.u8()?;
    let len = match r.u8()? {
        0xFE => r.number(2)?,
        0xFF => r.number(3)?,
        n => n.into(),
    };
    Some((tag, r.take(len as usize)?))
}

fn children(data: &[u8]) -> impl Iterator<Item = (u8, &[u8])> {
    let mut r = Reader(data);
    std::iter::from_fn(move || element(&mut r))
}

/// Reads the binary service information file: logos for each service number.
pub fn logos(file: &[u8]) -> BTreeMap<u32, Vec<LogoRef>> {
    let mut found = BTreeMap::new();
    for (tag, info) in children(file) {
        if tag == ELEMENT_SERVICE_INFORMATION {
            services(info, &mut found);
        }
    }
    found
}

fn services(data: &[u8], found: &mut BTreeMap<u32, Vec<LogoRef>>) {
    for (tag, body) in children(data) {
        match tag {
            ELEMENT_ENSEMBLE => services(body, found),
            ELEMENT_SERVICE => {
                let mut ids = Vec::new();
                let mut logos = Vec::new();
                for (tag, part) in children(body) {
                    if tag == ELEMENT_BEARER {
                        ids.extend(
                            children(part)
                                .filter(|a| a.0 == 0x80)
                                .filter_map(|a| service_id(a.1)),
                        );
                    } else if tag == ELEMENT_MEDIA {
                        logos.extend(
                            children(part)
                                .filter(|e| e.0 == ELEMENT_MULTIMEDIA)
                                .filter_map(|e| logo(e.1)),
                        );
                    }
                }
                for id in ids {
                    found.entry(id).or_default().extend(logos.iter().cloned());
                }
            }
            _ => {}
        }
    }
}

/// A binary content identifier: flags, optional ensemble, then the service number.
fn service_id(data: &[u8]) -> Option<u32> {
    let mut r = Reader(data);
    let flags = r.u8()?;
    if flags & 0x40 != 0 {
        r.take(3)?;
    }
    r.number(if flags & 0x10 != 0 { 4 } else { 2 })
}

fn logo(data: &[u8]) -> Option<LogoRef> {
    let (mut file, mut kind, mut width, mut height) = (None, 0, 0, 0);
    for (tag, value) in children(data) {
        let number = || Reader(value).number(value.len().min(4)).unwrap_or(0) as u16;
        match tag {
            0x82 => file = Some(String::from_utf8_lossy(value).into_owned()),
            0x83 => kind = number(),
            0x84 => width = number(),
            0x85 => height = number(),
            _ => {}
        }
    }
    // Two of the standard sizes are given by name only.
    if width == 0 || height == 0 {
        (width, height) = match kind {
            2 | 4 => (32, 32),
            3 | 5 | 6 => (112, 32),
            _ => (0, 0),
        };
    }
    Some(LogoRef {
        file: file?,
        width,
        height,
    })
}
