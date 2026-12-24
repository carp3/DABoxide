//! DAB+ audio superframes (TS 102 563): five 24 ms frames holding several AAC units.

use crate::{crc, rs};

/// How the AAC audio in a superframe is coded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AacFormat {
    /// Output rate is 48 kHz, otherwise 32 kHz.
    pub rate_48k: bool,
    /// Spectral band replication: the AAC core runs at half the output rate.
    pub sbr: bool,
    /// The AAC core has two channels.
    pub stereo: bool,
    /// Parametric stereo.
    pub ps: bool,
}

impl AacFormat {
    /// Sample rate of the AAC core in Hz.
    #[must_use]
    pub fn core_rate(&self) -> u32 {
        self.output_rate() >> u32::from(self.sbr)
    }

    #[must_use]
    pub fn output_rate(&self) -> u32 {
        if self.rate_48k { 48_000 } else { 32_000 }
    }

    /// AAC units per superframe, and where the first one starts.
    fn layout(&self) -> (usize, usize) {
        match (self.rate_48k, self.sbr) {
            (false, false) => (4, 8),
            (false, true) => (2, 5),
            (true, false) => (6, 11),
            (true, true) => (3, 6),
        }
    }
}

/// One AAC unit, `None` when it was damaged beyond repair.
pub type Unit = (AacFormat, Option<Vec<u8>>);

/// Groups decoded frames into superframes and splits them into AAC units.
pub struct Superframes {
    /// Reed-Solomon blocks per superframe, which is the bit rate divided by 8.
    blocks: usize,
    buffer: Vec<u8>,
    format: Option<AacFormat>,
    misses: u32,
}

impl Superframes {
    pub fn new(bitrate: u16) -> Self {
        Self {
            blocks: usize::from(bitrate) / 8,
            buffer: Vec::new(),
            format: None,
            misses: 0,
        }
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.format = None;
    }

    /// Adds one decoded 24 ms frame.
    pub fn feed(&mut self, frame: &[u8]) -> Vec<Unit> {
        self.buffer.extend_from_slice(frame);
        let size = self.blocks * rs::BLOCK;
        if self.blocks == 0 || self.buffer.len() < size {
            return Vec::new();
        }
        let mut sf = self.buffer[..size].to_vec();
        self.repair(&mut sf);
        if crc::fire_code_ok(&sf) {
            self.misses = 0;
            self.buffer.clear();
            self.split(&sf)
        } else if let Some(format) = self.format.filter(|_| self.misses < 3) {
            // Damaged, but the position is known from earlier superframes.
            self.misses += 1;
            self.buffer.clear();
            vec![(format, None); format.layout().0]
        } else {
            self.format = None;
            self.misses = 0;
            self.buffer.drain(..frame.len());
            Vec::new()
        }
    }

    /// Error-corrects every interleaved Reed-Solomon block.
    fn repair(&self, sf: &mut [u8]) {
        for b in 0..self.blocks {
            let mut block: [u8; rs::BLOCK] = std::array::from_fn(|i| sf[i * self.blocks + b]);
            if rs::repair(&mut block).is_some_and(|fixed| fixed > 0) {
                block
                    .iter()
                    .enumerate()
                    .for_each(|(i, &v)| sf[i * self.blocks + b] = v);
            }
        }
    }

    fn split(&mut self, sf: &[u8]) -> Vec<Unit> {
        let format = AacFormat {
            rate_48k: sf[2] & 0x40 != 0,
            sbr: sf[2] & 0x20 != 0,
            stereo: sf[2] & 0x10 != 0,
            ps: sf[2] & 0x08 != 0,
        };
        self.format = Some(format);
        let (count, first) = format.layout();
        // 12-bit start addresses of the second and later units.
        let nibble = |i: usize| usize::from(sf[3 + i / 2] >> (4 - 4 * (i % 2)) & 15);
        let mut starts = vec![first];
        starts.extend(
            (0..count - 1).map(|k| nibble(3 * k) << 8 | nibble(3 * k + 1) << 4 | nibble(3 * k + 2)),
        );
        starts.push(self.blocks * rs::DATA);
        starts
            .windows(2)
            .map(|w| {
                let unit = sf.get(w[0]..w[1]).filter(|u| u.len() > 2 && crc::check(u));
                (format, unit.map(|u| u[..u.len() - 2].to_vec()))
            })
            .collect()
    }
}
