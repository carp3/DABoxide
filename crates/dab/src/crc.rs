//! The checksums used throughout DAB.

/// CRC-16-CCITT with a chosen starting value.
#[must_use]
pub fn ccitt(data: &[u8], init: u16) -> u16 {
    remainder(data, 0x1021, init)
}

/// True when the last two bytes hold the inverted CRC of the rest, as in FIBs,
/// access units and data groups.
#[must_use]
pub fn check(block: &[u8]) -> bool {
    let Some((data, crc)) = block.split_last_chunk::<2>() else {
        return false;
    };
    !ccitt(data, 0xFFFF) == u16::from_be_bytes(*crc)
}

/// The fire code protecting a DAB+ superframe header (TS 102 563, 5.2).
#[must_use]
pub fn fire_code_ok(head: &[u8]) -> bool {
    head.len() >= 11
        && head[..11].iter().any(|&b| b != 0)
        && fire_code(&head[2..11]) == u16::from_be_bytes([head[0], head[1]])
}

/// Computes the fire code of the nine bytes that follow it.
#[must_use]
pub fn fire_code(data: &[u8]) -> u16 {
    remainder(data, 0x782F, 0)
}

#[must_use]
fn remainder(data: &[u8], poly: u16, init: u16) -> u16 {
    data.iter().fold(init, |crc, &byte| {
        (0..8).fold(crc ^ (u16::from(byte) << 8), |c, _| {
            if c & 0x8000 != 0 {
                (c << 1) ^ poly
            } else {
                c << 1
            }
        })
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn known_value() {
        assert_eq!(super::ccitt(b"123456789", 0xFFFF), 0x29B1);
        let mut block = b"123456789".to_vec();
        block.extend((!0x29B1u16).to_be_bytes());
        assert!(super::check(&block));
        block[3] ^= 1;
        assert!(!super::check(&block));
    }
}
