//! Wraps files as multimedia objects.

use crate::with_crc;

const SEGMENT: usize = 700;

/// A file with its content type and number.
pub struct File {
    pub id: u16,
    pub name: String,
    pub content: (u8, u16),
    pub data: Vec<u8>,
}

impl File {
    pub fn header(&self) -> Vec<u8> {
        let mut extension = vec![0xCC, self.name.len() as u8 + 1, 0xF0];
        extension.extend(self.name.as_bytes());
        let len = 7 + extension.len() as u64;
        // 28 bits of body size, 13 of header size, 6 of type and 9 of subtype.
        let core = (self.data.len() as u64) << 28
            | len << 15
            | u64::from(self.content.0) << 9
            | u64::from(self.content.1);
        let mut out = core.to_be_bytes()[1..].to_vec();
        out.extend(extension);
        out
    }

    /// The data groups of the file on its own, as a slideshow sends it.
    pub fn groups(&self) -> Vec<Vec<u8>> {
        let mut out = groups(3, self.id, &self.header());
        out.extend(self.body());
        out
    }

    pub fn body(&self) -> Vec<Vec<u8>> {
        groups(4, self.id, &self.data)
    }
}

/// Splits data into MSC data groups.
pub fn groups(kind: u8, id: u16, data: &[u8]) -> Vec<Vec<u8>> {
    let count = data.chunks(SEGMENT).count();
    data.chunks(SEGMENT)
        .enumerate()
        .map(|(n, part)| {
            let last = u16::from(n + 1 == count) << 15;
            let mut g = vec![0x70 | kind, 0];
            g.extend((last | n as u16).to_be_bytes());
            g.push(0x12);
            g.extend(id.to_be_bytes());
            g.extend((part.len() as u16).to_be_bytes());
            g.extend(part);
            with_crc(g)
        })
        .collect()
}
