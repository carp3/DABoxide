//! The fast information channel: describes the test multiplex.

use crate::spi::{PACKET_ADDRESS, SERVICE};
use crate::{Codec, Multiplex, with_crc};
use daboxide_dab::{Protection, SubChannel};

fn fig(kind: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![kind << 5 | body.len() as u8];
    out.extend(body);
    out
}

fn label(extension: u8, id: &[u8], name: &str) -> Vec<u8> {
    // Character set 15 is UTF-8.
    let mut body = vec![0xF0 | extension];
    body.extend(id);
    let mut text = name.as_bytes().to_vec();
    text.resize(16, b' ');
    body.extend(text);
    body.extend(0xFF00u16.to_be_bytes());
    fig(1, &body)
}

/// Packs all information groups into as many blocks as needed, sent in turn.
pub fn blocks(multiplex: &Multiplex, configs: &[SubChannel], logos: bool) -> Vec<[u8; 32]> {
    let mut figs = Vec::new();
    let id = multiplex.id.to_be_bytes();
    figs.push(fig(0, &[0, id[0], id[1], 0, 0]));
    figs.push(label(0, &id, &multiplex.name));
    figs.push(fig(0, &[9, 0, 0xE0, 1]));
    for (n, c) in configs.iter().enumerate() {
        let mut body = vec![1];
        body.extend(((n as u16) << 10 | c.start).to_be_bytes());
        match c.protection {
            Protection::Uep(index) => body.push(index),
            Protection::Eep { option, level } => {
                let v = 0x8000 | u16::from(option) << 12 | u16::from(level - 1) << 10 | c.size;
                body.extend(v.to_be_bytes());
            }
        }
        figs.push(fig(0, &body));
    }
    for (n, s) in multiplex.stations.iter().enumerate() {
        let sid = s.id.to_be_bytes();
        let kind = if s.codec == Codec::Aac { 63 } else { 0 };
        figs.push(fig(0, &[2, sid[0], sid[1], 1, kind, (n as u8) << 2 | 2]));
        figs.push(fig(0, &[8, sid[0], sid[1], 0, n as u8]));
        figs.push(fig(0, &[13, sid[0], sid[1], 1, 0, 0x42, 12, 60]));
        figs.push(fig(0, &[17, sid[0], sid[1], 0, s.programme_type]));
        figs.push(label(1, &sid, &s.name));
    }
    if logos {
        let sid = SERVICE.to_be_bytes();
        let long = |ext: u8, rest: &[u8]| fig(0, &[&[0x20 | ext][..], &sid, rest].concat());
        let sub = (configs.len() - 1) as u16;
        figs.push(long(2, &[1, 0xC0, 1 << 2]));
        figs.push(long(8, &[0, 0x80, 1]));
        figs.push(long(13, &[1, 0, 0xE1, 1]));
        let place = (sub << 10 | PACKET_ADDRESS).to_be_bytes();
        figs.push(fig(0, &[3, 0, 1 << 4, 60, place[0], place[1]]));
        figs.push(label(5, &sid, "Logos"));
    }

    let mut blocks = Vec::new();
    let mut current = Vec::new();
    for f in figs {
        if current.len() + f.len() > 30 {
            blocks.push(std::mem::take(&mut current));
        }
        current.extend(f);
    }
    blocks.push(current);
    blocks
        .into_iter()
        .map(|mut b| {
            if b.len() < 30 {
                b.push(0xFF);
            }
            b.resize(30, 0);
            let mut out = [0; 32];
            out.copy_from_slice(&with_crc(b));
            out
        })
        .collect()
}
