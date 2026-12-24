//! The main service channel: extracts one sub-channel from each 24 ms frame.

use crate::ensemble::SubChannel;
use crate::protection::Pattern;
use crate::tables::{CU_BITS, TIME_DELAY, dispersal};
use crate::viterbi::Viterbi;

const DEPTH: usize = 16;

/// Undoes time interleaving, error coding and energy dispersal for one sub-channel.
pub struct SubChannelDecoder {
    config: SubChannel,
    pattern: Pattern,
    history: [Vec<f32>; DEPTH],
    /// Frames received since the last break, up to `DEPTH`.
    filled: usize,
    next: usize,
    dispersal: Vec<u8>,
    viterbi: Viterbi,
    row: Vec<f32>,
    full: Vec<f32>,
}

impl SubChannelDecoder {
    pub fn new(config: SubChannel) -> Option<Self> {
        let pattern = Pattern::for_subchannel(config.size, config.protection)?;
        Some(Self {
            config,
            dispersal: dispersal(usize::from(pattern.bitrate) * 3),
            pattern,
            history: Default::default(),
            filled: 0,
            next: 0,
            viterbi: Viterbi::default(),
            row: Vec::new(),
            full: Vec::new(),
        })
    }

    pub fn config(&self) -> SubChannel {
        self.config
    }

    pub fn bitrate(&self) -> u16 {
        self.pattern.bitrate
    }

    /// Starts over after samples were lost.
    pub fn reset(&mut self) {
        self.filled = 0;
    }

    /// Adds the soft bits of one common interleaved frame. Returns the decoded bytes of
    /// the frame sent 15 frames earlier, once enough history is available.
    pub fn feed(&mut self, cif: &[f32]) -> Option<Vec<u8>> {
        let from = usize::from(self.config.start) * CU_BITS;
        let slice = cif.get(from..from + usize::from(self.config.size) * CU_BITS)?;
        let slot = &mut self.history[self.next];
        slot.clear();
        slot.extend_from_slice(slice);
        self.next = (self.next + 1) % DEPTH;
        self.filled = (self.filled + 1).min(DEPTH);
        if self.filled < DEPTH {
            return None;
        }
        // `next` now points at the oldest frame.
        self.row.clear();
        self.row.extend(
            (0..self.pattern.sent())
                .map(|i| self.history[(self.next + TIME_DELAY[i % 16]) % DEPTH][i]),
        );
        self.pattern.depuncture(&self.row, &mut self.full);
        let mut bytes = self.viterbi.decode(&self.full);
        bytes
            .iter_mut()
            .zip(&self.dispersal)
            .for_each(|(b, d)| *b ^= d);
        Some(bytes)
    }
}
