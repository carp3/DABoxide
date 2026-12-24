//! Constants and tables of transmission mode I, the only mode still in use.

use std::sync::LazyLock;

/// Samples in a transmission frame (96 ms).
pub const FRAME: usize = 196_608;
/// Samples in the silent gap that starts each frame.
pub const NULL: usize = 2656;
/// Samples in one symbol, including its guard interval.
pub const SYMBOL: usize = 2552;
pub const GUARD: usize = 504;
pub const FFT: usize = 2048;
/// Symbols per frame, including the phase reference symbol.
pub const SYMBOLS: usize = 76;
/// Carriers in use.
pub const CARRIERS: usize = 1536;
/// Soft bits carried by one symbol.
pub const SYMBOL_BITS: usize = 2 * CARRIERS;
/// Soft bits in one capacity unit, the granularity of sub-channels.
pub const CU_BITS: usize = 64;
/// Capacity units in one 24 ms common interleaved frame.
pub const CIF_CUS: usize = 864;
pub const CIF_BITS: usize = CIF_CUS * CU_BITS;

/// Delay, in 24 ms frames, of each bit position modulo 16 (EN 300 401, 12).
pub const TIME_DELAY: [usize; 16] = [0, 8, 4, 12, 2, 10, 6, 14, 1, 9, 5, 13, 3, 11, 7, 15];

/// Carrier number for each QPSK symbol after frequency interleaving (14.6.1).
pub static CARRIER_ORDER: LazyLock<Vec<i32>> = LazyLock::new(|| {
    let mut p = 0;
    let mut order = Vec::with_capacity(CARRIERS);
    for _ in 0..FFT {
        if (256..=1792).contains(&p) && p != 1024 {
            order.push(p - 1024);
        }
        p = (13 * p + 511) % 2048;
    }
    order
});

/// Puncturing vector PI 1 to PI 24 (table 13): which of 32 code bits are sent.
#[must_use]
pub fn puncturing(pi: usize) -> [bool; 32] {
    const ORDER: [usize; 8] = [0, 4, 2, 6, 1, 5, 3, 7];
    let mut kept = [1usize; 8];
    for i in 0..pi {
        kept[ORDER[i % 8]] += 1;
    }
    std::array::from_fn(|i| i % 4 < kept[i / 4])
}

/// The energy dispersal sequence, packed into bytes (10).
#[must_use]
pub fn dispersal(bytes: usize) -> Vec<u8> {
    let mut reg = 0x1FFu16;
    (0..bytes)
        .map(|_| {
            (0..8).fold(0u8, |out, _| {
                let bit = ((reg >> 8) ^ (reg >> 4)) & 1;
                reg = (reg << 1) | bit;
                (out << 1) | bit as u8
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interleaver_uses_every_carrier_once() {
        let mut c = CARRIER_ORDER.clone();
        assert_eq!(c.len(), CARRIERS);
        c.sort_unstable();
        c.dedup();
        assert_eq!((c.len(), c[0], c[CARRIERS - 1]), (CARRIERS, -768, 768));
        assert!(!c.contains(&0));
    }

    #[test]
    fn puncturing_sends_eight_more_than_its_index() {
        for pi in 1..=24 {
            assert_eq!(puncturing(pi).iter().filter(|&&b| b).count(), 8 + pi);
        }
    }

    #[test]
    fn dispersal_starts_as_specified() {
        // 0000 0111 1011 1110, from EN 300 401 clause 10.1.
        assert_eq!(dispersal(2), [0x07, 0xBE]);
    }
}
