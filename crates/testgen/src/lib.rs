//! Makes artificial DAB multiplexes, so that everything can be tested without a USB
//! stick and without recordings of real broadcasts.

mod audio;
mod fic;
mod modulator;
mod mot;
mod pad;
mod spi;

use daboxide_dab::protection::Pattern;
use daboxide_dab::{Protection, SubChannel, crc, rs, tables, viterbi};
use modulator::Modulator;
use std::collections::VecDeque;

/// How a test station is broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    /// DAB+ at 80 kbit/s, protection 3-A. The audio is silence.
    Aac,
    /// Original DAB at 64 kbit/s, UEP level 3. The audio is a steady tone.
    Mp2,
}

/// A station in the test multiplex.
#[derive(Debug, Clone)]
pub struct Station {
    pub id: u16,
    pub name: String,
    pub codec: Codec,
    pub programme_type: u8,
    /// Artist and title, sent as text with DL Plus tags.
    pub track: Option<(String, String)>,
    /// A slideshow image.
    pub image: Option<Vec<u8>>,
    /// A station logo of 128 by 128 pixels.
    pub logo: Option<Vec<u8>>,
}

/// Everything about the artificial signal.
#[derive(Debug, Clone)]
pub struct Multiplex {
    pub id: u16,
    pub name: String,
    pub stations: Vec<Station>,
    /// Signal to noise ratio in dB.
    pub snr: f32,
    /// Tuning error in Hz.
    pub offset: f32,
}

impl Station {
    #[must_use]
    pub fn new(id: u16, name: &str, codec: Codec) -> Self {
        Self {
            id,
            name: name.into(),
            codec,
            programme_type: 10,
            track: None,
            image: None,
            logo: None,
        }
    }
}

impl Multiplex {
    /// A multiplex showing off every feature, with pictures drawn here.
    #[must_use]
    pub fn demo() -> Self {
        let mut stations = vec![
            Station::new(0x1001, "Radio Oxide", Codec::Aac),
            Station::new(0x1002, "Café Zürich", Codec::Aac),
            Station::new(0x1003, "Classic Mono", Codec::Mp2),
        ];
        stations[0].track = Some(("The Carriers".into(), "Band III Blues".into()));
        stations[0].image = Some(picture(240, 240, [204, 82, 0]));
        stations[0].logo = Some(picture(128, 128, [58, 62, 64]));
        stations[1].track = Some(("Hélène & Søren".into(), "Größe".into()));
        stations[1].logo = Some(picture(128, 128, [45, 120, 190]));
        stations[2].track = Some(("Test Tone".into(), "Layer Two".into()));
        Self {
            id: 0x10FF,
            name: "DABoxide Test".into(),
            stations,
            snr: 25.0,
            offset: 3400.0,
        }
    }

    /// Produces `seconds` of unsigned 8-bit I/Q samples at 2.048 MS/s.
    #[must_use]
    pub fn samples(&self, seconds: f32) -> Vec<u8> {
        let mut generator = Generator::new(self);
        let frames = (seconds / 0.096).ceil() as usize;
        (0..frames).flat_map(|_| generator.next_frame()).collect()
    }
}

/// One sub-channel being sent.
struct Carrier {
    config: SubChannel,
    pattern: Pattern,
    source: Box<dyn Source>,
    dispersal: Vec<u8>,
    /// Coded frames, newest last, for time interleaving.
    history: VecDeque<Vec<u8>>,
}

/// Supplies the bytes of successive 24 ms frames.
trait Source: Send {
    fn frame(&mut self) -> Vec<u8>;
}

/// Produces the signal frame by frame.
pub struct Generator {
    carriers: Vec<Carrier>,
    fibs: Vec<[u8; 32]>,
    fib: usize,
    modulator: Modulator,
}

impl Generator {
    #[must_use]
    pub fn new(multiplex: &Multiplex) -> Self {
        let mut carriers: Vec<Carrier> = Vec::new();
        let mut start = 0;
        let mut add = |size: u16, protection: Protection, source: Box<dyn Source>| {
            let config = SubChannel {
                start,
                size,
                protection,
            };
            start += size;
            let pattern = Pattern::for_subchannel(size, protection).expect("valid profile");
            let dispersal = tables::dispersal(usize::from(pattern.bitrate) * 3);
            carriers.push(Carrier {
                config,
                pattern,
                source,
                dispersal,
                history: VecDeque::new(),
            });
        };
        for station in &multiplex.stations {
            match station.codec {
                Codec::Aac => add(
                    60,
                    Protection::Eep {
                        option: 0,
                        level: 3,
                    },
                    Box::new(audio::Aac::new(pad::Pad::new(station))),
                ),
                Codec::Mp2 => add(
                    48,
                    Protection::Uep(16),
                    Box::new(audio::Mp2::new(pad::Pad::new(station))),
                ),
            }
        }
        let logos = multiplex.stations.iter().any(|s| s.logo.is_some());
        if logos {
            let packets = Box::new(spi::Packets::new(multiplex));
            add(
                24,
                Protection::Eep {
                    option: 0,
                    level: 3,
                },
                packets,
            );
        }
        let configs: Vec<SubChannel> = carriers.iter().map(|c| c.config).collect();
        Self {
            fibs: fic::blocks(multiplex, &configs, logos),
            fib: 0,
            carriers,
            modulator: Modulator::new(multiplex.snr, multiplex.offset),
        }
    }

    /// The next 96 ms of samples.
    pub fn next_frame(&mut self) -> Vec<u8> {
        let mut bits = Vec::with_capacity((tables::SYMBOLS - 1) * tables::SYMBOL_BITS);
        for _ in 0..4 {
            let mut data = Vec::with_capacity(96);
            for _ in 0..3 {
                data.extend(self.fibs[self.fib % self.fibs.len()]);
                self.fib += 1;
            }
            data.iter_mut()
                .zip(tables::dispersal(96))
                .for_each(|(b, d)| *b ^= d);
            bits.extend(Pattern::fic().puncture(&viterbi::encode(&data)));
        }
        for _ in 0..4 {
            let mut cif = vec![0u8; tables::CIF_BITS];
            for carrier in &mut self.carriers {
                let from = usize::from(carrier.config.start) * tables::CU_BITS;
                for (i, bit) in carrier.next().into_iter().enumerate() {
                    cif[from + i] = bit;
                }
            }
            bits.extend(cif);
        }
        self.modulator.frame(&bits)
    }
}

impl Carrier {
    fn next(&mut self) -> Vec<u8> {
        let mut data = self.source.frame();
        data.iter_mut()
            .zip(&self.dispersal)
            .for_each(|(b, d)| *b ^= d);
        self.history
            .push_back(self.pattern.puncture(&viterbi::encode(&data)));
        if self.history.len() > 16 {
            self.history.pop_front();
        }
        let newest = self.history.len() - 1;
        (0..self.pattern.sent())
            .map(|i| {
                newest
                    .checked_sub(tables::TIME_DELAY[i % 16])
                    .map_or(0, |age| self.history[age][i])
            })
            .collect()
    }
}

/// Appends the inverted CRC used by almost every DAB structure.
fn with_crc(mut data: Vec<u8>) -> Vec<u8> {
    let crc = !crc::ccitt(&data, 0xFFFF);
    data.extend(crc.to_be_bytes());
    data
}

/// Adds Reed-Solomon parity to the 110 data bytes of each interleaved block.
fn with_parity(data: &[u8]) -> Vec<u8> {
    let blocks = data.len() / rs::DATA;
    let mut out = data.to_vec();
    out.resize(blocks * rs::BLOCK, 0);
    for b in 0..blocks {
        let block: [u8; rs::DATA] = std::array::from_fn(|i| data[i * blocks + b]);
        for (i, p) in rs::parity(&block).into_iter().enumerate() {
            out[(rs::DATA + i) * blocks + b] = p;
        }
    }
    out
}

/// Draws a simple PNG: a circle on a coloured background.
#[must_use]
pub fn picture(width: u32, height: u32, colour: [u8; 3]) -> Vec<u8> {
    let mut raw = Vec::new();
    for y in 0..height {
        raw.push(0);
        for x in 0..width {
            let (dx, dy) = (2 * x as i32 - width as i32, 2 * y as i32 - height as i32);
            let inside = dx * dx + dy * dy < (height * height / 3) as i32;
            raw.extend(if inside { [246, 241, 235] } else { colour });
        }
    }
    let chunk = |kind: &[u8; 4], data: &[u8]| {
        let mut out = (data.len() as u32).to_be_bytes().to_vec();
        let mut body = kind.to_vec();
        body.extend(data);
        out.extend(&body);
        out.extend(crc32(&body).to_be_bytes());
        out
    };
    let mut head = width.to_be_bytes().to_vec();
    head.extend(height.to_be_bytes());
    head.extend([8, 2, 0, 0, 0]);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(chunk(b"IHDR", &head));
    png.extend(chunk(
        b"IDAT",
        &miniz_oxide::deflate::compress_to_vec_zlib(&raw, 9),
    ));
    png.extend(chunk(b"IEND", &[]));
    png
}

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |crc, &b| {
        (0..8).fold(crc ^ u32::from(b), |c, _| {
            if c & 1 != 0 {
                c >> 1 ^ 0xEDB8_8320
            } else {
                c >> 1
            }
        })
    })
}
