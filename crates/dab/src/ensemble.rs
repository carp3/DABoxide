//! The multiplex description sent in fast information groups (EN 300 401, 5 to 8).

use crate::charset;
use crate::protection::{Protection, uep_size};
use std::collections::BTreeMap;

/// Position and protection of a sub-channel within each 24 ms frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubChannel {
    /// First capacity unit.
    pub start: u16,
    /// Number of capacity units.
    pub size: u16,
    pub protection: Protection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioKind {
    /// MPEG layer II, the original DAB.
    Mp2,
    /// HE-AAC v2, known as DAB+.
    Aac,
}

/// Where a service component is carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    Audio { subchannel: u8, kind: AudioKind },
    Stream { subchannel: u8 },
    Packet { id: u16 },
}

/// Location of a packet mode component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketAddress {
    pub subchannel: u8,
    pub address: u16,
    pub data_groups: bool,
    /// 60 for MOT.
    pub data_type: u8,
}

/// Programme type (TS 101 756, table 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgrammeType(pub u8);

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Service {
    pub id: u32,
    /// Full name, up to 16 characters.
    pub name: String,
    /// Abbreviated name, up to 8 characters.
    pub short_name: String,
    pub programme_type: Option<ProgrammeType>,
    pub components: Vec<Component>,
}

impl Service {
    /// The audio of this service, if it is a radio station.
    #[must_use]
    pub fn audio(&self) -> Option<(u8, AudioKind)> {
        self.components.iter().find_map(|c| match c {
            Component::Audio { subchannel, kind } => Some((*subchannel, *kind)),
            _ => None,
        })
    }
}

/// Everything known about the multiplex on one channel.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ensemble {
    pub id: Option<u16>,
    pub name: String,
    /// Extended country code.
    pub ecc: Option<u8>,
    pub services: BTreeMap<u32, Service>,
    pub subchannels: BTreeMap<u8, SubChannel>,
    pub(crate) packets: BTreeMap<u16, PacketAddress>,
    /// Applications of each service component: (service, component number) to (type, data).
    pub(crate) applications: BTreeMap<(u32, u8), Vec<Application>>,
    /// Components by their number within a service, from FIG 0/8.
    numbered: BTreeMap<(u32, u8), Numbered>,
}

/// An application type and its settings.
type Application = (u16, Vec<u8>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Numbered {
    SubChannel(u8),
    Packet(u16),
}

/// Slideshow, in FIG 0/13.
pub const APP_SLIDESHOW: u16 = 2;
/// Service and programme information, which includes station logos.
pub const APP_SPI: u16 = 7;

impl Ensemble {
    /// Radio stations with a known name and location, in order of service number.
    pub fn stations(&self) -> impl Iterator<Item = &Service> {
        self.services.values().filter(|s| {
            !s.name.is_empty()
                && s.audio()
                    .is_some_and(|(sub, _)| self.subchannels.contains_key(&sub))
        })
    }

    /// The X-PAD application numbers that carry a station's slideshow and information.
    pub(crate) fn pad_types(&self, service: u32) -> (u8, Option<u8>) {
        let find = |wanted: u16| {
            self.applications
                .iter()
                .filter(|((sid, _), _)| *sid == service)
                .flat_map(|(_, apps)| apps)
                .find(|(kind, data)| *kind == wanted && data.len() >= 2)
                .map(|(_, data)| data[0] & 31)
        };
        (find(APP_SLIDESHOW).unwrap_or(12), find(APP_SPI))
    }

    /// Packet mode channels that carry service information and logos.
    pub(crate) fn spi_addresses(&self) -> Vec<PacketAddress> {
        self.applications
            .iter()
            .filter(|(_, apps)| apps.iter().any(|a| a.0 == APP_SPI))
            .filter_map(|(key, _)| match self.numbered.get(key) {
                Some(Numbered::Packet(id)) => self.packets.get(id),
                Some(Numbered::SubChannel(_)) => None,
                // Without FIG 0/8, the first component is the only candidate.
                None => self
                    .services
                    .get(&key.0)?
                    .components
                    .iter()
                    .find_map(|c| match c {
                        Component::Packet { id } => self.packets.get(id),
                        _ => None,
                    }),
            })
            .copied()
            .collect()
    }

    /// Applies one fast information block.
    pub fn apply(&mut self, fib: &[u8; 30]) {
        let mut rest = &fib[..];
        while let Some((&head, tail)) = rest.split_first() {
            let len = usize::from(head & 31);
            if head == 0xFF || len == 0 || tail.len() < len {
                return;
            }
            let (field, after) = tail.split_at(len);
            match head >> 5 {
                0 => {
                    self.fig0(field);
                }
                1 => {
                    self.fig1(field);
                }
                _ => {}
            }
            rest = after;
        }
    }

    fn service(&mut self, id: u32) -> &mut Service {
        self.services.entry(id).or_insert_with(|| Service {
            id,
            ..Default::default()
        })
    }

    /// Labels.
    fn fig1(&mut self, f: &[u8]) -> Option<()> {
        let (charset, extension) = (f[0] >> 4, f[0] & 7);
        let id_len = match extension {
            0 | 1 => 2,
            5 => 4,
            _ => return None,
        };
        let id = f
            .get(1..=id_len)?
            .iter()
            .fold(0, |v, &b| v << 8 | u32::from(b));
        let text = f.get(1 + id_len..17 + id_len)?;
        let mask = f.get(17 + id_len..19 + id_len)?;
        let mask = u16::from_be_bytes([mask[0], mask[1]]);
        let name = charset::clean(text, charset);
        if extension == 0 {
            self.id = Some(id as u16);
            self.name = name;
        } else {
            // The mask marks the characters that form the short name.
            let short: Vec<u8> = text
                .iter()
                .enumerate()
                .filter(|(i, _)| mask >> (15 - i) & 1 == 1)
                .map(|(_, &b)| b)
                .collect();
            let service = self.service(id);
            // The mask counts bytes, so it can cut a UTF-8 character in half.
            let short = charset::clean(&short, charset);
            service.short_name = short.trim_end_matches('\u{FFFD}').into();
            service.name = name;
        }
        Some(())
    }

    /// Multiplex structure.
    fn fig0(&mut self, f: &[u8]) -> Option<()> {
        // Skip the next configuration and information about other multiplexes.
        if f[0] & 0xC0 != 0 {
            return None;
        }
        let long = f[0] & 0x20 != 0;
        let mut r = Reader(&f[1..]);
        match f[0] & 31 {
            0 => self.id = Some(r.u16()?),
            1 => {
                while !r.0.is_empty() {
                    let head = r.u16()?;
                    let (id, start) = ((head >> 10) as u8, head & 0x3FF);
                    let b = r.u8()?;
                    let sub = if b & 0x80 != 0 {
                        let size = u16::from(b & 3) << 8 | u16::from(r.u8()?);
                        let protection = Protection::Eep {
                            option: b >> 4 & 7,
                            level: (b >> 2 & 3) + 1,
                        };
                        SubChannel {
                            start,
                            size,
                            protection,
                        }
                    } else {
                        let Some(size) = uep_size(b & 63) else {
                            continue;
                        };
                        SubChannel {
                            start,
                            size,
                            protection: Protection::Uep(b & 63),
                        }
                    };
                    self.subchannels.insert(id, sub);
                }
            }
            2 => {
                while !r.0.is_empty() {
                    let sid = r.service(long)?;
                    let mut components = Vec::new();
                    for _ in 0..r.u8()? & 15 {
                        let (a, b) = (r.u8()?, r.u8()?);
                        components.push(match a >> 6 {
                            0 => {
                                let kind = match a & 63 {
                                    63 => AudioKind::Aac,
                                    _ => AudioKind::Mp2,
                                };
                                Component::Audio {
                                    subchannel: b >> 2,
                                    kind,
                                }
                            }
                            1 => Component::Stream { subchannel: b >> 2 },
                            3 => Component::Packet {
                                id: u16::from(a & 63) << 6 | u16::from(b >> 2),
                            },
                            _ => continue,
                        });
                    }
                    self.service(sid).components = components;
                }
            }
            3 => {
                while !r.0.is_empty() {
                    let head = r.u16()?;
                    let kind = r.u8()?;
                    let place = r.u16()?;
                    if head & 1 != 0 {
                        r.u16()?;
                    }
                    self.packets.insert(
                        head >> 4,
                        PacketAddress {
                            subchannel: (place >> 10) as u8,
                            address: place & 0x3FF,
                            data_groups: kind & 0x80 == 0,
                            data_type: kind & 63,
                        },
                    );
                }
            }
            8 => {
                while !r.0.is_empty() {
                    let sid = r.service(long)?;
                    let head = r.u8()?;
                    let b = r.u8()?;
                    let place = if b & 0x80 == 0 {
                        Numbered::SubChannel(b & 63)
                    } else {
                        Numbered::Packet(u16::from(b & 15) << 8 | u16::from(r.u8()?))
                    };
                    if head & 0x80 != 0 {
                        r.u8()?;
                    }
                    self.numbered.insert((sid, head & 15), place);
                }
            }
            9 => {
                r.u8()?;
                self.ecc = Some(r.u8()?);
            }
            13 => {
                while !r.0.is_empty() {
                    let sid = r.service(long)?;
                    let head = r.u8()?;
                    let mut apps = Vec::new();
                    for _ in 0..head & 15 {
                        let v = r.u16()?;
                        apps.push((v >> 5, r.take(usize::from(v & 31))?.to_vec()));
                    }
                    self.applications.insert((sid, head >> 4), apps);
                }
            }
            17 => {
                while !r.0.is_empty() {
                    let sid = r.u16()?;
                    let flags = r.u8()?;
                    if flags & 0x20 != 0 {
                        r.u8()?;
                    }
                    if flags & 0x10 != 0 {
                        r.u8()?;
                    }
                    let code = r.u8()? & 31;
                    self.service(sid.into()).programme_type = Some(ProgrammeType(code));
                }
            }
            _ => {}
        }
        Some(())
    }
}

/// Reads big-endian fields, returning `None` at the end of the data.
pub(crate) struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(n)?;
        self.0 = tail;
        Some(head)
    }

    pub fn number(&mut self, bytes: usize) -> Option<u32> {
        Some(
            self.take(bytes)?
                .iter()
                .fold(0, |v, &b| v << 8 | u32::from(b)),
        )
    }

    pub fn u8(&mut self) -> Option<u8> {
        self.number(1).map(|v| v as u8)
    }

    pub fn u16(&mut self) -> Option<u16> {
        self.number(2).map(|v| v as u16)
    }

    fn service(&mut self, long: bool) -> Option<u32> {
        self.number(if long { 4 } else { 2 })
    }
}
