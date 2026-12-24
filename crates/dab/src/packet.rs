//! Packet mode data (EN 300 401, 5.3.2).

use crate::crc;

/// Rebuilds data groups from the packets of one address.
pub struct PacketDecoder {
    address: u16,
    group: Vec<u8>,
    next: Option<u8>,
}

impl PacketDecoder {
    pub fn new(address: u16) -> Self {
        Self {
            address,
            group: Vec::new(),
            next: None,
        }
    }

    /// Adds one decoded 24 ms frame and returns the data groups it completes.
    pub fn feed(&mut self, mut frame: &[u8]) -> Vec<Vec<u8>> {
        let mut groups = Vec::new();
        while let Some(&head) = frame.first() {
            let len = (usize::from(head >> 6) + 1) * 24;
            let packet = frame.get(..len).filter(|p| crc::check(p));
            let Some(packet) = packet else {
                // Either damaged or part of the error correction packets, which have no
                // checksum. Counters reveal whether anything of ours was lost.
                frame = frame.get(24..).unwrap_or(&[]);
                continue;
            };
            frame = &frame[len..];
            if u16::from(packet[0] & 3) << 8 | u16::from(packet[1]) != self.address {
                continue;
            }
            let (first, last) = (packet[0] & 8 != 0, packet[0] & 4 != 0);
            let count = packet[0] >> 4 & 3;
            let Some(data) = packet.get(3..3 + usize::from(packet[2] & 127)) else {
                continue;
            };
            if first {
                self.group.clear();
            } else if self.next != Some(count) {
                self.next = None;
                continue;
            }
            self.next = Some((count + 1) & 3);
            self.group.extend_from_slice(data);
            if last {
                self.next = None;
                groups.push(std::mem::take(&mut self.group));
            }
        }
        groups
    }
}
