//! Minimal valid audio frames that carry associated data.

use crate::pad::Pad;
use crate::{Source, with_crc, with_parity};
use daboxide_dab::crc;
use std::collections::VecDeque;

/// Collects bits, most significant first.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    used: usize,
}

impl Bits {
    fn put(&mut self, value: u32, count: usize) {
        for i in (0..count).rev() {
            if self.used.is_multiple_of(8) {
                self.out.push(0);
            }
            let last = self.out.len() - 1;
            self.out[last] |= ((value >> i & 1) as u8) << (7 - self.used % 8);
            self.used += 1;
        }
    }
}

/// DAB+ at 80 kbit/s: three silent 48 kHz stereo units per superframe, with SBR.
pub struct Aac {
    pad: Pad,
    frames: VecDeque<Vec<u8>>,
}

const BLOCKS: usize = 10;

impl Aac {
    pub fn new(pad: Pad) -> Self {
        Self {
            pad,
            frames: VecDeque::new(),
        }
    }

    /// A data element with the associated data, then two silent channels.
    fn unit(&mut self, size: usize) -> Vec<u8> {
        let pad = self.pad.next();
        let mut b = Bits::default();
        b.put(4 << 5, 8);
        b.put(pad.len() as u32, 8);
        pad.iter().for_each(|&v| b.put(v.into(), 8));
        // Channel pair without a common window, each with no active bands.
        b.put(1, 3);
        b.put(0, 4);
        b.put(0, 1);
        for _ in 0..2 {
            b.put(100, 8); // global gain
            b.put(0, 1 + 2 + 1 + 6 + 1); // long window, no bands, no prediction
            b.put(0, 3); // no pulses, noise shaping or gain control
        }
        // Fill the rest, as an encoder at constant bit rate does.
        while b.used / 8 + 20 < size - 2 {
            let count = (size - 2 - b.used / 8 - 12).min(200);
            b.put(6, 3);
            if count >= 15 {
                b.put(15, 4);
                b.put(count as u32 - 14, 8);
            } else {
                b.put(count as u32, 4);
            }
            b.put(0, 4 + 4);
            (1..count).for_each(|_| b.put(0xA5, 8));
        }
        b.put(7, 3);
        b.out.resize(size - 2, 0);
        with_crc(b.out)
    }
}

impl Source for Aac {
    fn frame(&mut self) -> Vec<u8> {
        if self.frames.is_empty() {
            let end = 110 * BLOCKS;
            let starts = [6, 6 + (end - 6) / 3, 6 + 2 * (end - 6) / 3, end];
            let mut sf = vec![0; 6];
            // 48 kHz with SBR and a stereo core.
            sf[2] = 0x70;
            sf[3] = (starts[1] >> 4) as u8;
            sf[4] = (starts[1] << 4) as u8 | (starts[2] >> 8) as u8;
            sf[5] = starts[2] as u8;
            for w in starts.windows(2) {
                let unit = self.unit(w[1] - w[0]);
                sf.extend(unit);
            }
            let check = crc::fire_code(&sf[2..11]);
            sf[..2].copy_from_slice(&check.to_be_bytes());
            let coded = with_parity(&sf);
            self.frames = coded.chunks(coded.len() / 5).map(<[u8]>::to_vec).collect();
        }
        self.frames.pop_front().unwrap_or_default()
    }
}

/// Original DAB: 64 kbit/s mono at 48 kHz with one steady subband.
pub struct Mp2 {
    pad: Pad,
}

impl Mp2 {
    pub fn new(pad: Pad) -> Self {
        Self { pad }
    }
}

impl Source for Mp2 {
    fn frame(&mut self) -> Vec<u8> {
        const SIZE: usize = 192;
        let mut b = Bits::default();
        b.put(0xFFFC, 16); // layer II with checksum
        b.put(4, 4); // 64 kbit/s
        b.put(1, 2); // 48 kHz
        b.put(0, 2);
        b.put(0b1100_0100, 8); // mono, original
        b.put(0, 16);
        // Allocation: only subband 1 is used, with 15 steps.
        for band in 0..27 {
            let width = match band {
                0..=10 => 4,
                11..=22 => 3,
                _ => 2,
            };
            b.put(if band == 1 { 3 } else { 0 }, width);
        }
        b.put(0b10, 2); // one scale factor for the whole frame
        b.put(12, 6);
        (0..36).for_each(|_| b.put(12, 4));
        // The checksum covers part of the header, the allocation and scale factor choice.
        let covered = 88 + 2;
        let bits = (16..32).chain(48..48 + covered);
        let check = bits.fold(0xFFFFu16, |c, i| {
            let bit = b.out[i / 8] >> (7 - i % 8) & 1;
            let top = (c >> 15) as u8 ^ bit;
            (c << 1) ^ if top != 0 { 0x8005 } else { 0 }
        });
        b.out[4..6].copy_from_slice(&check.to_be_bytes());

        let pad = self.pad.next();
        let (extended, fixed) = pad.split_at(pad.len() - 2);
        let mut frame = b.out;
        frame.resize(SIZE - 2 - 4 - extended.len(), 0);
        frame.extend(extended);
        frame.extend([0; 4]);
        frame.extend(fixed);
        frame
    }
}
