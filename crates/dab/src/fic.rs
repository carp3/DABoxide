//! The fast information channel, which describes the multiplex.

use crate::crc;
use crate::protection::Pattern;
use crate::tables::dispersal;
use crate::viterbi::Viterbi;

/// Fast information blocks in one transmission frame.
pub const FIBS: usize = 12;

pub struct FicDecoder {
    pattern: Pattern,
    dispersal: Vec<u8>,
    viterbi: Viterbi,
    full: Vec<f32>,
}

impl Default for FicDecoder {
    fn default() -> Self {
        Self {
            pattern: Pattern::fic(),
            dispersal: dispersal(96),
            viterbi: Viterbi::default(),
            full: Vec::new(),
        }
    }
}

impl FicDecoder {
    /// Decodes the first three data symbols of a frame and returns the intact blocks.
    pub fn decode(&mut self, soft: &[f32]) -> Vec<[u8; 30]> {
        let mut good = Vec::with_capacity(FIBS);
        for part in soft.chunks_exact(self.pattern.sent()) {
            self.pattern.depuncture(part, &mut self.full);
            let mut bytes = self.viterbi.decode(&self.full);
            bytes
                .iter_mut()
                .zip(&self.dispersal)
                .for_each(|(b, d)| *b ^= d);
            good.extend(bytes.chunks_exact(32).filter(|b| crc::check(b)).map(|b| {
                let mut fib = [0; 30];
                fib.copy_from_slice(&b[..30]);
                fib
            }));
        }
        good
    }
}
