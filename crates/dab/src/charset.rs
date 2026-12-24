//! Text encodings used by labels (TS 101 756, 5.2).

/// The EBU Latin based repertoire, from code 0x00 to 0x1F.
const LOW: &str = "\0ĘĮŲĂĖĎȘȚĊ\n\u{b}ĠĹŻŃąęįųăėďșțċŇĚġĺż\u{ad}";
/// The same, from code 0x7B.
const HIGH: &str = "«ů»ĽĦ\
áàéèíìóòúùÑÇŞß¡Ÿâäêëîïôöûüñçşğıÿ\
ĶŅ©ĢĞěňőŐ€£$ĀĒĪŪķņĻģļİńűŰ¿ľ°āēīū\
ÁÀÉÈÍÌÓÒÚÙŘČŠŽÐĿÂÄÊËÎÏÔÖÛÜřčšžđŀ\
ÃÅÆŒŷÝÕØÞŊŔĆŚŹŤðãåæœŵýõøþŋŕćśźťħ";

fn ebu_latin(byte: u8) -> char {
    match byte {
        0x00..=0x1F => LOW.chars().nth(byte.into()),
        0x24 => Some('ł'),
        0x5C => Some('Ů'),
        0x5E => Some('Ł'),
        0x60 => Some('Ą'),
        0x7B..=0xFF => HIGH.chars().nth(usize::from(byte) - 0x7B),
        _ => Some(byte.into()),
    }
    .unwrap_or('\u{FFFD}')
}

/// Decodes text in one of DAB's character sets, without trimming.
#[must_use]
pub fn decode(bytes: &[u8], charset: u8) -> String {
    match charset {
        6 => {
            let units = bytes
                .chunks_exact(2)
                .map(|b| u16::from_be_bytes([b[0], b[1]]));
            char::decode_utf16(units)
                .map(|c| c.unwrap_or('\u{FFFD}'))
                .collect()
        }
        15 => String::from_utf8_lossy(bytes).into_owned(),
        4 => bytes.iter().map(|&b| char::from(b)).collect(),
        _ => bytes.iter().map(|&b| ebu_latin(b)).collect(),
    }
}

/// Decodes and tidies text for display: no control codes, no padding.
#[must_use]
pub fn clean(bytes: &[u8], charset: u8) -> String {
    tidy(&decode(bytes, charset))
}

/// Removes control codes and repeated spaces.
#[must_use]
pub fn tidy(text: &str) -> String {
    let text: String = text
        .chars()
        .filter(|&c| c != '\u{ad}' && c != '\u{1f}')
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_complete() {
        assert_eq!(LOW.chars().count(), 0x20);
        assert_eq!(HIGH.chars().count(), 0x100 - 0x7B);
    }

    #[test]
    fn decodes_german() {
        assert_eq!(
            clean(&[0x4D, 0x99, 0x6E, 0x63, 0x68, 0x65, 0x6E, 0x20, 0x20], 0),
            "München"
        );
        assert_eq!(
            clean(&[0x91, 0x97, 0x99, 0x8D, 0xD1, 0xD7, 0xD9], 0),
            "äöüßÄÖÜ"
        );
        assert_eq!(clean("Ελλάδα".as_bytes(), 15), "Ελλάδα");
    }
}
