//! Text and images sent along with the audio.

use crate::mot::File;
use crate::{Station, with_crc};
use std::collections::VecDeque;

const LENGTHS: [usize; 8] = [4, 6, 8, 12, 16, 24, 32, 48];

/// Produces the associated data for successive audio frames.
pub struct Pad {
    /// Contents for each frame: application type and data.
    cycle: Vec<Vec<(u8, Vec<u8>)>>,
    queue: VecDeque<Vec<(u8, Vec<u8>)>>,
}

impl Pad {
    pub fn new(station: &Station) -> Self {
        let mut cycle = Vec::new();
        if let Some((artist, title)) = &station.track {
            for group in label(artist, title) {
                for (n, part) in group.chunks(48).enumerate() {
                    cycle.push(vec![(if n == 0 { 2 } else { 3 }, part.to_vec())]);
                }
            }
        }
        if let Some(image) = &station.image {
            let file = File {
                id: 7,
                name: "cover.png".into(),
                content: (2, 3),
                data: image.clone(),
            };
            for group in file.groups() {
                let len = with_crc((group.len() as u16).to_be_bytes().to_vec());
                for (n, part) in group.chunks(48).enumerate() {
                    let content = (if n == 0 { 12 } else { 13 }, part.to_vec());
                    cycle.push(if n == 0 {
                        vec![(1, len.clone()), content]
                    } else {
                        vec![content]
                    });
                }
            }
        }
        Self {
            cycle,
            queue: VecDeque::new(),
        }
    }

    /// The data for one frame, in transmission order, at most 58 bytes long.
    pub fn next(&mut self) -> Vec<u8> {
        if self.queue.is_empty() {
            self.queue.extend(self.cycle.iter().cloned());
        }
        let Some(contents) = self.queue.pop_front() else {
            return vec![0, 0];
        };
        let mut list = Vec::new();
        let mut data = Vec::new();
        for (kind, mut part) in contents {
            let index = LENGTHS.iter().position(|&l| l >= part.len()).unwrap_or(7);
            part.resize(LENGTHS[index], 0);
            list.push((index as u8) << 5 | kind);
            data.extend(part);
        }
        list.push(0);
        list.extend(data);
        list.reverse();
        // Variable size, with a contents list.
        list.extend([0x20, 0x02]);
        list
    }
}

/// The text in up to 16 byte segments, then DL Plus tags pointing at artist and title.
fn label(artist: &str, title: &str) -> Vec<Vec<u8>> {
    let text = format!("{artist} - {title}");
    let bytes = text.as_bytes();
    let count = bytes.chunks(16).count();
    let mut out: Vec<Vec<u8>> = bytes
        .chunks(16)
        .enumerate()
        .map(|(n, part)| {
            let flags = u8::from(n == 0) << 6 | u8::from(n + 1 == count) << 5;
            let second = if n == 0 { 0xF0 } else { (n as u8) << 4 };
            let mut g = vec![flags | (part.len() - 1) as u8, second];
            g.extend(part);
            with_crc(g)
        })
        .collect();
    let tag =
        |kind: u8, start: usize, part: &str| [kind, start as u8, part.chars().count() as u8 - 1];
    let mut plus = vec![0x72, 6, 0x05];
    plus.extend(tag(4, 0, artist));
    plus.extend(tag(1, artist.chars().count() + 3, title));
    out.push(with_crc(plus));
    out
}
