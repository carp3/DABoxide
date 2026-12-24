//! Soft-decision Viterbi decoder for DAB's rate 1/4, constraint length 7 code.

use std::sync::LazyLock;

pub const POLYNOMIALS: [u32; 4] = [0o133, 0o171, 0o145, 0o133];
/// Zero bits added after the data to return the encoder to its first state.
pub const TAIL: usize = 6;
const STATES: usize = 64;
const HALF: usize = STATES / 2;

/// Signs of the four expected soft bits on the branch from state `2j` with a 0 bit.
///
/// A state holds the last six bits with the newest in bit 5, so states `j` and
/// `j + 32` both follow from states `2j` and `2j + 1`. Every polynomial uses the
/// first and last register bits, so the other three branches differ only in sign.
static SIGNS: LazyLock<[[f32; HALF]; 4]> = LazyLock::new(|| {
    POLYNOMIALS.map(|p| {
        std::array::from_fn(|j| {
            if ((2 * j as u32) & p).count_ones() & 1 == 0 {
                1.0
            } else {
                -1.0
            }
        })
    })
});

/// Reusable decoder memory.
#[derive(Default)]
pub struct Viterbi {
    decisions: Vec<[u8; STATES]>,
}

impl Viterbi {
    /// Decodes depunctured soft bits (four per data bit, positive meaning 0) into
    /// packed bytes. `soft` must cover the data and the six tail bits.
    pub fn decode(&mut self, soft: &[f32]) -> Vec<u8> {
        let steps = soft.len() / 4;
        let bits = steps.saturating_sub(TAIL);
        self.decisions.clear();
        self.decisions.resize(steps, [0; STATES]);
        let signs = &*SIGNS;
        let mut metric = [-1e9f32; STATES];
        metric[0] = 0.0;

        for (t, (s, chosen)) in soft.chunks_exact(4).zip(&mut self.decisions).enumerate() {
            let mut score = [0f32; HALF];
            for (sign, &value) in signs.iter().zip(s) {
                for j in 0..HALF {
                    score[j] += sign[j] * value;
                }
            }
            let even: [f32; HALF] = std::array::from_fn(|j| metric[2 * j]);
            let odd: [f32; HALF] = std::array::from_fn(|j| metric[2 * j + 1]);
            let (low, high) = metric.split_at_mut(HALF);
            let (chose_low, chose_high) = chosen.split_at_mut(HALF);
            for j in 0..HALF {
                let (a, b) = (even[j] + score[j], odd[j] - score[j]);
                low[j] = if b > a { b } else { a };
                chose_low[j] = u8::from(b > a);
            }
            for j in 0..HALF {
                let (a, b) = (even[j] - score[j], odd[j] + score[j]);
                high[j] = if b > a { b } else { a };
                chose_high[j] = u8::from(b > a);
            }
            if t % 32 == 31 {
                // Keep the numbers small, so no precision is lost over long blocks.
                let best = metric.iter().copied().fold(f32::MIN, f32::max);
                metric.iter_mut().for_each(|m| *m -= best);
            }
        }

        let mut out = vec![0u8; bits.div_ceil(8)];
        let mut state = 0;
        for (t, chosen) in self.decisions.iter().enumerate().rev() {
            if t < bits {
                out[t / 8] |= ((state >> 5) as u8) << (7 - t % 8);
            }
            state = (state & 31) << 1 | chosen[state] as usize;
        }
        out
    }
}

/// The matching encoder, used to make test signals: returns one byte per code bit.
#[must_use]
pub fn encode(data: &[u8]) -> Vec<u8> {
    let bits = data
        .iter()
        .flat_map(|b| (0..8).rev().map(move |i| b >> i & 1));
    let mut register = 0u32;
    let mut out = Vec::with_capacity((data.len() * 8 + TAIL) * 4);
    for bit in bits.chain([0; TAIL]) {
        register = register >> 1 | u32::from(bit) << 6;
        out.extend(POLYNOMIALS.map(|p| ((register & p).count_ones() & 1) as u8));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrects_errors() {
        let data: Vec<u8> = (0..96u32).map(|i| (i * 37 + 11) as u8).collect();
        let mut soft: Vec<f32> = encode(&data)
            .iter()
            .map(|&b| if b == 0 { 1.0 } else { -1.0 })
            .collect();
        for s in soft.iter_mut().step_by(9) {
            *s = -*s;
        }
        assert_eq!(Viterbi::default().decode(&soft), data);
    }
}
