//! Ties the pieces together: samples in, events out.

use crate::ensemble::{AudioKind, Ensemble, PacketAddress};
use crate::mot::{ImageKind, MotAssembler, MotObject};
use crate::msc::SubChannelDecoder;
use crate::ofdm::{Demodulator, Frame, Output};
use crate::packet::PacketDecoder;
use crate::pad::{DynamicLabel, PadDecoder, PadEvent};
use crate::spi::{self, LogoRef};
use crate::superframe::{AacFormat, Superframes};
use crate::tables::{CIF_BITS, SYMBOL_BITS};
use std::collections::BTreeMap;

/// Reception quality, reported for every 96 ms of samples.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Signal {
    /// A DAB multiplex is being received.
    pub locked: bool,
    /// Signal to noise ratio in dB, or 0 when not locked.
    pub snr: f32,
    /// Tuning error in Hz.
    pub offset: f32,
    /// Input level relative to full scale, in dB.
    pub level: f32,
    /// Share of information blocks received intact, 0 to 1.
    pub intact: f32,
}

/// Compressed audio for the selected station. `data` is `None` for a damaged frame, so
/// that the player can bridge the gap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioFrame {
    /// An AAC unit of 960 samples per channel.
    Aac {
        format: AacFormat,
        data: Option<Vec<u8>>,
    },
    /// An MPEG layer II frame.
    Mp2 { data: Option<Vec<u8>> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Signal(Signal),
    /// The station list or multiplex description changed.
    Ensemble(Box<Ensemble>),
    Audio(AudioFrame),
    Label(DynamicLabel),
    /// A slideshow image for the selected station.
    Image {
        kind: ImageKind,
        image: MotObject,
    },
    /// A station logo.
    Logo {
        service: u32,
        width: u16,
        height: u16,
        kind: ImageKind,
        data: Vec<u8>,
    },
}

/// Content type of the file that lists stations and their logos.
const SERVICE_INFORMATION: (u8, u16) = (7, 0);

struct Station {
    service: u32,
    channel: SubChannelDecoder,
    audio: Audio,
    pad: PadDecoder,
}

enum Audio {
    Aac(Superframes),
    Mp2,
}

/// A packet mode channel carrying logos.
struct Logos {
    address: PacketAddress,
    channel: SubChannelDecoder,
    packets: PacketDecoder,
    files: MotAssembler,
}

/// The complete receiver for one channel.
#[derive(Default)]
pub struct Decoder {
    demodulator: Demodulator,
    ensemble: Ensemble,
    selected: Option<u32>,
    station: Option<Station>,
    logos: Vec<Logos>,
    logo_refs: BTreeMap<u32, Vec<LogoRef>>,
    logo_files: BTreeMap<String, (ImageKind, Vec<u8>)>,
    logos_sent: Vec<(u32, String)>,
    events: Vec<Event>,
}

impl Decoder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Chooses which station's audio, text and images to decode.
    pub fn select(&mut self, service: Option<u32>) {
        if self.selected != service {
            self.selected = service;
            self.station = None;
            self.update_channels();
        }
    }

    /// Starts over, after changing channel. The chosen station stays chosen.
    pub fn reset(&mut self) {
        let demodulator = std::mem::take(&mut self.demodulator);
        *self = Self {
            demodulator,
            selected: self.selected,
            ..Self::default()
        };
        self.demodulator.reset();
    }

    #[must_use]
    pub fn ensemble(&self) -> &Ensemble {
        &self.ensemble
    }

    /// Data rate of the selected station in kbit/s.
    #[must_use]
    pub fn bitrate(&self) -> Option<u16> {
        self.station.as_ref().map(|s| s.channel.bitrate())
    }

    /// Adds unsigned 8-bit I/Q samples and returns what was decoded from them.
    pub fn push(&mut self, iq: &[u8]) -> Vec<Event> {
        self.demodulator.push(iq);
        while let Some(output) = self.demodulator.take() {
            match output {
                Output::Frame(frame) => self.frame(&frame),
                Output::Nothing { level } => {
                    self.events.push(Event::Signal(Signal {
                        locked: false,
                        snr: 0.0,
                        offset: 0.0,
                        level,
                        intact: 0.0,
                    }));
                }
            }
        }
        std::mem::take(&mut self.events)
    }

    fn frame(&mut self, frame: &Frame) {
        self.events.push(Event::Signal(Signal {
            locked: true,
            snr: frame.snr,
            offset: frame.offset,
            level: frame.level,
            intact: frame.fibs.len() as f32 / crate::fic::FIBS as f32,
        }));
        let mut ensemble = self.ensemble.clone();
        frame.fibs.iter().for_each(|fib| ensemble.apply(fib));
        if ensemble != self.ensemble {
            self.ensemble = ensemble;
            self.events
                .push(Event::Ensemble(Box::new(self.ensemble.clone())));
            self.update_channels();
        }
        if !frame.continuous {
            if let Some(s) = &mut self.station {
                s.channel.reset();
                if let Audio::Aac(superframes) = &mut s.audio {
                    superframes.reset();
                }
            }
            self.logos.iter_mut().for_each(|l| l.channel.reset());
        }
        // The first three symbols are the information channel, the rest hold four CIFs.
        for cif in frame.soft[3 * SYMBOL_BITS..].chunks_exact(CIF_BITS) {
            self.station(cif);
            self.logos(cif);
        }
    }

    /// Creates or replaces sub-channel decoders after the multiplex changed.
    fn update_channels(&mut self) {
        let ensemble = &self.ensemble;
        let wanted = self.selected.and_then(|id| {
            let (sub, kind) = ensemble.services.get(&id)?.audio()?;
            Some((id, *ensemble.subchannels.get(&sub)?, kind))
        });
        if let Some((service, config, kind)) = wanted {
            let (slideshow, information) = ensemble.pad_types(service);
            match &mut self.station {
                Some(s) if s.service == service && s.channel.config() == config => {
                    s.pad.configure(slideshow, information);
                }
                _ => {
                    self.station = SubChannelDecoder::new(config).map(|channel| Station {
                        service,
                        audio: match kind {
                            AudioKind::Aac => Audio::Aac(Superframes::new(channel.bitrate())),
                            AudioKind::Mp2 => Audio::Mp2,
                        },
                        channel,
                        pad: PadDecoder::new(slideshow, information),
                    });
                }
            }
        }
        for address in ensemble.spi_addresses() {
            let Some(&config) = ensemble.subchannels.get(&address.subchannel) else {
                continue;
            };
            let known = self
                .logos
                .iter()
                .any(|l| l.address == address && l.channel.config() == config);
            if known || !address.data_groups {
                continue;
            }
            self.logos.retain(|l| l.address != address);
            if let Some(channel) = SubChannelDecoder::new(config) {
                self.logos.push(Logos {
                    address,
                    channel,
                    packets: PacketDecoder::new(address.address),
                    files: MotAssembler::new(),
                });
            }
        }
    }

    fn station(&mut self, cif: &[f32]) {
        let Some(station) = &mut self.station else {
            return;
        };
        let Some(bytes) = station.channel.feed(cif) else {
            return;
        };
        let mut pads = Vec::new();
        match &mut station.audio {
            Audio::Aac(superframes) => {
                for (format, data) in superframes.feed(&bytes) {
                    if let Some(unit) = &data {
                        station.pad.feed_aac(unit, &mut pads);
                    }
                    self.events
                        .push(Event::Audio(AudioFrame::Aac { format, data }));
                }
            }
            Audio::Mp2 => {
                // Low sampling rate audio spans two frames, and only the first has a header.
                let good = bytes.len() > 4 && bytes[0] == 0xFF && bytes[1] & 0xF0 == 0xF0;
                if good {
                    let mono = bytes[3] >> 6 == 3;
                    station
                        .pad
                        .feed_mp2(&bytes, station.channel.bitrate(), mono, &mut pads);
                }
                self.events
                    .push(Event::Audio(AudioFrame::Mp2 { data: Some(bytes) }));
            }
        }
        let mut files = Vec::new();
        for pad in pads {
            match pad {
                PadEvent::Label(label) => self.events.push(Event::Label(label)),
                PadEvent::Image(image) => {
                    if let Some(kind) = image.image_kind() {
                        self.events.push(Event::Image { kind, image });
                    }
                }
                PadEvent::Information(file) => files.push(file),
            }
        }
        self.information(files);
    }

    fn logos(&mut self, cif: &[f32]) {
        let mut files = Vec::new();
        for logos in &mut self.logos {
            let Some(bytes) = logos.channel.feed(cif) else {
                continue;
            };
            for group in logos.packets.feed(&bytes) {
                files.extend(logos.files.group(&group));
                files.extend(logos.files.take_listed());
            }
        }
        self.information(files);
    }

    /// Matches logo files with the stations they belong to, whichever arrives first.
    fn information(&mut self, files: Vec<MotObject>) {
        if files.is_empty() {
            return;
        }
        for file in files {
            if let Some(kind) = file.image_kind() {
                self.logo_files.insert(file.name, (kind, file.data));
            } else if file.content == SERVICE_INFORMATION {
                for (service, refs) in spi::logos(&file.data) {
                    let known = self.logo_refs.entry(service).or_default();
                    refs.into_iter().for_each(|r| {
                        if !known.contains(&r) {
                            known.push(r);
                        }
                    });
                }
            }
        }
        for (&service, refs) in &self.logo_refs {
            for logo in refs {
                let Some((kind, data)) = self.logo_files.get(&logo.file) else {
                    continue;
                };
                let key = (service, logo.file.clone());
                if !self.logos_sent.contains(&key) {
                    self.logos_sent.push(key);
                    self.events.push(Event::Logo {
                        service,
                        width: logo.width,
                        height: logo.height,
                        kind: *kind,
                        data: data.clone(),
                    });
                }
            }
        }
    }
}
