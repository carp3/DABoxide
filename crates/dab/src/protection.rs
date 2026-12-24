//! Error protection profiles: how strongly each part of a sub-channel is coded.

use crate::tables::{CU_BITS, puncturing};

/// Protection of a sub-channel, as announced in FIG 0/1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protection {
    /// Unequal protection: an index into table 8 of EN 300 401. Used by older DAB.
    Uep(u8),
    /// Equal protection, set A (option 0) or B (option 1), level 1 to 4.
    Eep { option: u8, level: u8 },
}

impl std::fmt::Display for Protection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Uep(i) => write!(f, "UEP {}", UEP.get(*i as usize).map_or(0, |u| u.2)),
            Self::Eep { option, level } => {
                write!(f, "EEP {level}-{}", if *option == 0 { 'A' } else { 'B' })
            }
        }
    }
}

/// (kbit/s, capacity units, level, block counts L1-L4, puncturing PI1-PI4)
type Uep = (u16, u16, u8, [u8; 4], [u8; 4]);

/// Tables 8 and 15 of EN 300 401, in the order of the table index.
#[rustfmt::skip]
const UEP: [Uep; 64] = [
    (32, 16, 5, [3, 4, 17, 0], [5, 3, 2, 0]),
    (32, 21, 4, [3, 3, 18, 0], [11, 6, 5, 0]),
    (32, 24, 3, [3, 4, 14, 3], [15, 9, 6, 8]),
    (32, 29, 2, [3, 4, 14, 3], [22, 13, 8, 13]),
    (32, 35, 1, [3, 5, 13, 3], [24, 17, 12, 17]),
    (48, 24, 5, [4, 3, 26, 3], [5, 4, 2, 3]),
    (48, 29, 4, [3, 4, 26, 3], [9, 6, 4, 6]),
    (48, 35, 3, [3, 4, 26, 3], [15, 10, 6, 9]),
    (48, 42, 2, [3, 4, 26, 3], [24, 14, 8, 15]),
    (48, 52, 1, [3, 5, 25, 3], [24, 18, 13, 18]),
    (56, 29, 5, [6, 10, 23, 3], [5, 4, 2, 3]),
    (56, 35, 4, [6, 10, 23, 3], [9, 6, 4, 5]),
    (56, 42, 3, [6, 12, 21, 3], [16, 7, 6, 9]),
    (56, 52, 2, [6, 10, 23, 3], [23, 13, 8, 13]),
    (64, 32, 5, [6, 9, 31, 2], [5, 3, 2, 3]),
    (64, 42, 4, [6, 9, 33, 0], [11, 6, 5, 0]),
    (64, 48, 3, [6, 12, 27, 3], [16, 8, 6, 9]),
    (64, 58, 2, [6, 10, 29, 3], [23, 13, 8, 13]),
    (64, 70, 1, [6, 11, 28, 3], [24, 18, 12, 18]),
    (80, 40, 5, [6, 10, 41, 3], [6, 3, 2, 3]),
    (80, 52, 4, [6, 10, 41, 3], [11, 6, 5, 6]),
    (80, 58, 3, [6, 11, 40, 3], [16, 8, 6, 7]),
    (80, 70, 2, [6, 10, 41, 3], [23, 13, 8, 13]),
    (80, 84, 1, [6, 10, 41, 3], [24, 17, 12, 18]),
    (96, 48, 5, [7, 9, 53, 3], [5, 4, 2, 4]),
    (96, 58, 4, [7, 10, 52, 3], [9, 6, 4, 6]),
    (96, 70, 3, [6, 12, 51, 3], [16, 9, 6, 10]),
    (96, 84, 2, [6, 10, 53, 3], [22, 12, 9, 12]),
    (96, 104, 1, [6, 13, 50, 3], [24, 18, 13, 19]),
    (112, 58, 5, [14, 17, 50, 3], [5, 4, 2, 5]),
    (112, 70, 4, [11, 21, 49, 3], [9, 6, 4, 8]),
    (112, 84, 3, [11, 23, 47, 3], [16, 8, 6, 9]),
    (112, 104, 2, [11, 21, 49, 3], [23, 12, 9, 14]),
    (128, 64, 5, [12, 19, 62, 3], [5, 3, 2, 4]),
    (128, 84, 4, [11, 21, 61, 3], [11, 6, 5, 7]),
    (128, 96, 3, [11, 22, 60, 3], [16, 9, 6, 10]),
    (128, 116, 2, [11, 21, 61, 3], [22, 12, 9, 14]),
    (128, 140, 1, [11, 20, 62, 3], [24, 17, 13, 19]),
    (160, 80, 5, [11, 19, 87, 3], [5, 4, 2, 4]),
    (160, 104, 4, [11, 23, 83, 3], [11, 6, 5, 9]),
    (160, 116, 3, [11, 24, 82, 3], [16, 8, 6, 11]),
    (160, 140, 2, [11, 21, 85, 3], [22, 11, 9, 13]),
    (160, 168, 1, [11, 22, 84, 3], [24, 18, 12, 19]),
    (192, 96, 5, [11, 20, 110, 3], [6, 4, 2, 5]),
    (192, 116, 4, [11, 22, 108, 3], [10, 6, 4, 9]),
    (192, 140, 3, [11, 24, 106, 3], [16, 10, 6, 11]),
    (192, 168, 2, [11, 20, 110, 3], [22, 13, 9, 13]),
    (192, 208, 1, [11, 21, 109, 3], [24, 20, 13, 24]),
    (224, 116, 5, [12, 22, 131, 3], [8, 6, 2, 6]),
    (224, 140, 4, [12, 26, 127, 3], [12, 8, 4, 11]),
    (224, 168, 3, [11, 20, 134, 3], [16, 10, 7, 9]),
    (224, 208, 2, [11, 22, 132, 3], [24, 16, 10, 15]),
    (224, 232, 1, [11, 24, 130, 3], [24, 20, 12, 20]),
    (256, 128, 5, [11, 24, 154, 3], [6, 5, 2, 5]),
    (256, 168, 4, [11, 24, 154, 3], [12, 9, 5, 10]),
    (256, 192, 3, [11, 27, 151, 3], [16, 10, 7, 10]),
    (256, 232, 2, [11, 22, 156, 3], [24, 14, 10, 13]),
    (256, 280, 1, [11, 26, 152, 3], [24, 19, 14, 18]),
    (320, 160, 5, [11, 26, 200, 3], [8, 5, 2, 6]),
    (320, 208, 4, [11, 25, 201, 3], [13, 9, 5, 10]),
    (320, 280, 2, [11, 26, 200, 3], [24, 17, 9, 17]),
    (384, 192, 5, [11, 27, 247, 3], [8, 6, 2, 7]),
    (384, 280, 3, [11, 24, 250, 3], [16, 9, 7, 10]),
    (384, 416, 1, [12, 28, 245, 3], [24, 20, 14, 23]),
];

/// Capacity units of an unequally protected sub-channel.
#[must_use]
pub fn uep_size(index: u8) -> Option<u16> {
    UEP.get(index as usize).map(|u| u.1)
}

/// A puncturing pattern: which bits of the full rate 1/4 code are transmitted.
pub struct Pattern {
    /// Data rate in kbit/s.
    pub bitrate: u16,
    keep: Vec<bool>,
    sent: usize,
}

impl Pattern {
    /// Builds a pattern from (number of 128-bit blocks, puncturing index) pairs.
    #[must_use]
    pub fn new(bitrate: u16, blocks: &[(usize, usize)]) -> Self {
        let mut keep = Vec::new();
        for &(count, pi) in blocks.iter().filter(|b| b.0 > 0) {
            keep.extend(puncturing(pi).iter().copied().cycle().take(count * 128));
        }
        keep.extend([true, true, false, false].iter().copied().cycle().take(24));
        let sent = keep.iter().filter(|&&k| k).count();
        Self {
            bitrate,
            keep,
            sent,
        }
    }

    /// The pattern protecting the fast information channel.
    #[must_use]
    pub fn fic() -> Self {
        Self::new(32, &[(21, 16), (3, 15)])
    }

    /// The pattern of a sub-channel, or `None` if the size does not fit the profile.
    #[must_use]
    pub fn for_subchannel(size: u16, protection: Protection) -> Option<Self> {
        let pattern = match protection {
            Protection::Uep(index) => {
                let &(bitrate, _, _, blocks, pi) = UEP.get(index as usize)?;
                let plan: [_; 4] = std::array::from_fn(|i| (blocks[i].into(), pi[i].into()));
                Self::new(bitrate, &plan)
            }
            Protection::Eep { option, level } => {
                let l = usize::from(level).checked_sub(1).filter(|&l| l < 4)?;
                if option == 0 {
                    let n = usize::from(size) / [12, 8, 6, 4][l];
                    if n == 0 {
                        return None;
                    }
                    let plan = match l {
                        0 => [(6 * n - 3, 24), (3, 23)],
                        1 if n == 1 => [(5, 13), (1, 12)],
                        1 => [(2 * n - 3, 14), (4 * n + 3, 13)],
                        2 => [(6 * n - 3, 8), (3, 7)],
                        _ => [(4 * n - 3, 3), (2 * n + 3, 2)],
                    };
                    Self::new(8 * n as u16, &plan)
                } else if option == 1 {
                    let n = usize::from(size) / [27, 21, 18, 15][l];
                    if n == 0 {
                        return None;
                    }
                    let (a, b) = [(10, 9), (6, 5), (4, 3), (2, 1)][l];
                    Self::new(32 * n as u16, &[(24 * n - 3, a), (3, b)])
                } else {
                    return None;
                }
            }
        };
        // Unequal protection may leave up to 8 padding bits at the end.
        let capacity = usize::from(size) * CU_BITS;
        (pattern.sent <= capacity && pattern.sent + 8 >= capacity).then_some(pattern)
    }

    /// Transmitted bits, not counting padding.
    #[must_use]
    pub fn sent(&self) -> usize {
        self.sent
    }

    /// Restores the removed bits as "unknown" (zero).
    pub fn depuncture(&self, soft: &[f32], out: &mut Vec<f32>) {
        out.clear();
        let mut soft = soft.iter();
        out.extend(
            self.keep
                .iter()
                .map(|&k| if k { *soft.next().unwrap_or(&0.0) } else { 0.0 }),
        );
    }

    /// Removes the bits that are not transmitted, for test signals.
    #[must_use]
    pub fn puncture(&self, code: &[u8]) -> Vec<u8> {
        self.keep
            .iter()
            .zip(code)
            .filter(|(k, _)| **k)
            .map(|(_, &b)| b)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mistyped table entry would break these sums.
    #[test]
    fn uep_table_is_consistent() {
        for (i, &(rate, size, ..)) in UEP.iter().enumerate() {
            let p = Pattern::for_subchannel(size, Protection::Uep(i as u8))
                .unwrap_or_else(|| panic!("index {i} does not fit"));
            assert_eq!(p.keep.len(), (usize::from(rate) * 24 + 6) * 4, "index {i}");
        }
    }

    #[test]
    fn eep_profiles_fill_their_subchannels() {
        for n in 1..=24u16 {
            for level in 1..=4u8 {
                for (option, units, rate) in
                    [(0, [12, 8, 6, 4], 8 * n), (1, [27, 21, 18, 15], 32 * n)]
                {
                    let size = n * units[level as usize - 1];
                    let p = Pattern::for_subchannel(size, Protection::Eep { option, level })
                        .unwrap_or_else(|| panic!("{n} {level} {option}"));
                    assert_eq!(p.bitrate, rate);
                    assert_eq!(p.sent, usize::from(size) * CU_BITS);
                    assert_eq!(p.keep.len(), (usize::from(rate) * 24 + 6) * 4);
                }
            }
        }
    }
}
