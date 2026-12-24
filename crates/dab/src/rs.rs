//! Reed-Solomon (120, 110) decoder used by DAB+ (TS 102 563, 6.1).
//!
//! Shortened from (255, 245) over GF(256) with polynomial 0x11D and roots a^0 to a^9,
//! so it repairs up to five damaged bytes in each block.

use std::sync::LazyLock;

pub const BLOCK: usize = 120;
pub const DATA: usize = 110;
const PARITY: usize = BLOCK - DATA;

struct Field {
    exp: [u8; 512],
    log: [usize; 256],
}

static GF: LazyLock<Field> = LazyLock::new(|| {
    let (mut exp, mut log) = ([0u8; 512], [0usize; 256]);
    let mut v = 1u16;
    for i in 0..255 {
        exp[i] = v as u8;
        exp[i + 255] = v as u8;
        log[v as usize] = i;
        v <<= 1;
        if v & 0x100 != 0 {
            v ^= 0x11D;
        }
    }
    Field { exp, log }
});

fn mul(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        0
    } else {
        GF.exp[GF.log[a as usize] + GF.log[b as usize]]
    }
}

fn inv(a: u8) -> u8 {
    GF.exp[255 - GF.log[a as usize]]
}

fn syndromes(block: &[u8; BLOCK]) -> [u8; PARITY] {
    std::array::from_fn(|r| block.iter().fold(0, |acc, &c| mul(acc, GF.exp[r]) ^ c))
}

/// Repairs `block` in place. Returns the number of bytes corrected, or `None` when
/// there are too many errors, in which case the block is left as it was.
pub fn repair(block: &mut [u8; BLOCK]) -> Option<usize> {
    let syn = syndromes(block);
    if syn == [0; PARITY] {
        return Some(0);
    }
    // Berlekamp-Massey: find the error locator polynomial.
    let mut loc = vec![1u8];
    let mut prev = vec![1u8];
    let (mut len, mut gap, mut last) = (0usize, 1usize, 1u8);
    for n in 0..PARITY {
        let delta = (1..=len.min(loc.len() - 1)).fold(syn[n], |d, i| d ^ mul(loc[i], syn[n - i]));
        if delta == 0 {
            gap += 1;
            continue;
        }
        let scale = mul(delta, inv(last));
        let mut next = loc.clone();
        next.resize(loc.len().max(prev.len() + gap), 0);
        for (i, &v) in prev.iter().enumerate() {
            next[i + gap] ^= mul(scale, v);
        }
        if 2 * len <= n {
            prev = loc;
            last = delta;
            len = n + 1 - len;
            gap = 1;
        } else {
            gap += 1;
        }
        loc = next;
    }
    if len > PARITY / 2 {
        return None;
    }
    // Chien search: an error at power p of a makes the polynomial zero at a^-p.
    let places: Vec<usize> = (0..BLOCK)
        .filter(|p| {
            loc.iter().enumerate().fold(0, |acc, (i, &v)| {
                acc ^ mul(v, GF.exp[(255 * i - p * i % 255) % 255])
            }) == 0
        })
        .collect();
    if places.len() != len {
        return None;
    }
    // Solve for the error values with the first syndromes.
    let mut m: Vec<Vec<u8>> = (0..len)
        .map(|r| {
            places
                .iter()
                .map(|p| GF.exp[p * r % 255])
                .chain([syn[r]])
                .collect()
        })
        .collect();
    for c in 0..len {
        let pivot = (c..len).find(|&r| m[r][c] != 0)?;
        m.swap(c, pivot);
        let f = inv(m[c][c]);
        m[c].iter_mut().for_each(|v| *v = mul(*v, f));
        let row = m[c].clone();
        for (r, other) in m.iter_mut().enumerate() {
            let f = other[c];
            if r != c && f != 0 {
                other
                    .iter_mut()
                    .zip(&row)
                    .for_each(|(v, &x)| *v ^= mul(f, x));
            }
        }
    }
    let mut fixed = *block;
    for (row, p) in m.iter().zip(&places) {
        fixed[BLOCK - 1 - p] ^= row[len];
    }
    if syndromes(&fixed) != [0; PARITY] {
        return None;
    }
    *block = fixed;
    Some(len)
}

/// Computes the ten parity bytes, for test signals.
#[must_use]
pub fn parity(data: &[u8; DATA]) -> [u8; PARITY] {
    // Generator polynomial, highest power first.
    let mut g = vec![1u8];
    for &root in &GF.exp[..PARITY] {
        let mut next = g.clone();
        next.push(0);
        for (i, &v) in g.iter().enumerate() {
            next[i + 1] ^= mul(v, root);
        }
        g = next;
    }
    let mut rem = [0u8; PARITY];
    for &d in data {
        let f = d ^ rem[0];
        rem.rotate_left(1);
        rem[PARITY - 1] = 0;
        rem.iter_mut()
            .zip(&g[1..])
            .for_each(|(r, &c)| *r ^= mul(f, c));
    }
    rem
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_up_to_five_errors() {
        let data: [u8; DATA] = std::array::from_fn(|i| (i * 73 + 5) as u8);
        let mut good = [0u8; BLOCK];
        good[..DATA].copy_from_slice(&data);
        good[DATA..].copy_from_slice(&parity(&data));
        for seed in 0..200usize {
            for errors in 0..=5 {
                let mut bad = good;
                for e in 0..errors {
                    bad[(seed * 7 + e * 23) % BLOCK] ^= (seed + e * 31) as u8 | 1;
                }
                assert_eq!(repair(&mut bad), Some(errors), "seed {seed}");
                assert_eq!(bad, good);
            }
        }
    }

    #[test]
    fn leaves_hopeless_blocks_alone() {
        let mut bad: [u8; BLOCK] = std::array::from_fn(|i| (i * i * 31 + 7) as u8);
        let before = bad;
        if repair(&mut bad).is_none() {
            assert_eq!(bad, before);
        }
    }
}
