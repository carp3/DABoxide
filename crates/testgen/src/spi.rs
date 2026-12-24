//! Station logos, sent as files in a packet mode channel.

use crate::mot::{self, File};
use crate::{Multiplex, Source, with_crc};
use std::collections::VecDeque;

pub const SERVICE: u32 = 0xE0D0_10FF;
pub const PACKET_ADDRESS: u16 = 5;

/// Frame size of the 32 kbit/s channel used here.
const FRAME: usize = 96;

pub struct Packets {
    cycle: Vec<Vec<u8>>,
    queue: VecDeque<Vec<u8>>,
}

fn element(tag: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    if body.len() < 0xFE {
        out.push(body.len() as u8);
    } else {
        out.push(0xFE);
        out.extend((body.len() as u16).to_be_bytes());
    }
    out.extend(body);
    out
}

impl Packets {
    pub fn new(multiplex: &Multiplex) -> Self {
        let ensemble = multiplex.id.to_be_bytes();
        let mut files = Vec::new();
        let mut services = element(0x80, &[&[0xE0][..], &ensemble].concat());
        for s in &multiplex.stations {
            let Some(logo) = &s.logo else { continue };
            let name = format!("{:04x}.png", s.id);
            let id = [&[0x40, 0xE0][..], &ensemble, &s.id.to_be_bytes()].concat();
            let media = [
                element(0x82, name.as_bytes()),
                element(0x83, &[1]),
                element(0x84, &128u16.to_be_bytes()),
                element(0x85, &128u16.to_be_bytes()),
            ]
            .concat();
            let service = [
                element(0x29, &element(0x80, &id)),
                element(0x13, &element(0x2B, &media)),
            ]
            .concat();
            services.extend(element(0x28, &service));
            files.push(File {
                id: s.id,
                name,
                content: (2, 3),
                data: logo.clone(),
            });
        }
        let info = element(0x03, &element(0x26, &services));
        files.push(File {
            id: 99,
            name: "si.EIB".into(),
            content: (7, 0),
            data: info,
        });

        let mut listing = Vec::new();
        for f in &files {
            listing.extend(f.id.to_be_bytes());
            listing.extend(f.header());
        }
        let mut directory = (listing.len() as u32 + 13).to_be_bytes().to_vec();
        directory.extend((files.len() as u16).to_be_bytes());
        directory.extend([0; 5]);
        directory.extend([0; 2]);
        directory.extend(listing);

        let mut cycle = mot::groups(6, 1, &directory);
        files.iter().for_each(|f| cycle.extend(f.body()));
        let mut counter = 0;
        let packets = cycle.iter().flat_map(|g| {
            let count = g.chunks(91).count();
            g.chunks(91)
                .enumerate()
                .map(|(n, part)| {
                    let position = u8::from(n == 0) << 3 | u8::from(n + 1 == count) << 2;
                    let mut p = vec![
                        0xC0 | (counter & 3) << 4 | position | (PACKET_ADDRESS >> 8) as u8,
                        PACKET_ADDRESS as u8,
                        part.len() as u8,
                    ];
                    counter += 1;
                    p.extend(part);
                    p.resize(FRAME - 2, 0);
                    with_crc(p)
                })
                .collect::<Vec<_>>()
        });
        Self {
            cycle: packets.collect(),
            queue: VecDeque::new(),
        }
    }
}

impl Source for Packets {
    fn frame(&mut self) -> Vec<u8> {
        if self.queue.is_empty() {
            self.queue.extend(self.cycle.iter().cloned());
        }
        self.queue.pop_front().unwrap_or_else(|| vec![0; FRAME])
    }
}
