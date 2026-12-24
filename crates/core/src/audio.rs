//! Turns compressed audio frames into sound at 48 kHz stereo.

use crate::output::RATE;
use crate::resample::Resampler;
use daboxide_dab::{AacFormat, AudioFrame};
use rusty_aac::{AacDecoder, config::StreamConfig};
use symphonia_bundle_mp3::MpaDecoder;
use symphonia_core::codecs::audio::well_known::CODEC_ID_MP2;
use symphonia_core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia_core::packet::PacketRef;
use symphonia_core::units::{Duration, Timestamp};

/// How often a lost unit is replaced by repeating the last good one.
const REPEATS: u32 = 2;

#[derive(Default)]
pub struct Decoder {
    aac: Option<Aac>,
    mp2: Mp2,
    resampler: Resampler,
}

struct Aac {
    format: AacFormat,
    decoder: AacDecoder,
    last: Vec<u8>,
    missing: u32,
}

#[derive(Default)]
struct Mp2 {
    decoder: Option<MpaDecoder>,
    /// First half of a low sampling rate frame, which takes 48 ms.
    half: Vec<u8>,
}

impl Decoder {
    /// Decodes a frame to interleaved stereo at [`RATE`]. Damaged frames are bridged.
    pub fn decode(&mut self, frame: &AudioFrame) -> Vec<f32> {
        let (samples, channels, rate) = match frame {
            AudioFrame::Aac { format, data } => {
                if self.aac.as_ref().is_none_or(|a| a.format != *format) {
                    self.aac = Some(Aac::new(*format));
                }
                match &mut self.aac {
                    Some(aac) => aac.decode(data.as_deref()),
                    None => return Vec::new(),
                }
            }
            AudioFrame::Mp2 { data } => match self.mp2.decode(data.as_deref()) {
                Some(sound) => sound,
                None => return Vec::new(),
            },
        };
        let stereo: Vec<f32> = match channels {
            1 => samples.iter().flat_map(|&s| [s, s]).collect(),
            _ => samples,
        };
        self.resampler.convert(&stereo, rate, RATE)
    }
}

type Sound = (Vec<f32>, u16, u32);

impl Aac {
    fn new(format: AacFormat) -> Self {
        let config = StreamConfig {
            frame_length: 960,
            sbr: format.sbr,
            sbr_explicitly_absent: !format.sbr,
            ps: format.ps,
            ext_sample_rate: format.output_rate(),
            ..StreamConfig::lc(2, format.core_rate(), 1 + u8::from(format.stereo))
        };
        let decoder = AacDecoder::with_stream_config(config);
        Self {
            format,
            decoder,
            last: Vec::new(),
            missing: 0,
        }
    }

    /// A lost unit is covered by the previous one, then by silence. Neighbouring units
    /// overlap, so the changes are smooth.
    fn decode(&mut self, unit: Option<&[u8]>) -> Sound {
        let decoded = unit.and_then(|u| {
            let sound = self.decoder.decode(u, None).ok()?;
            self.last = u.to_vec();
            self.missing = 0;
            Some(sound)
        });
        let sound = decoded.or_else(|| {
            self.missing += 1;
            if self.missing <= REPEATS && !self.last.is_empty() {
                let mut sound = self.decoder.decode(&self.last, None).ok()?;
                let volume = 0.7f32.powi(self.missing as i32);
                sound.samples.iter_mut().for_each(|s| *s *= volume);
                Some(sound)
            } else {
                self.decoder.decode(silence(self.format.stereo), None).ok()
            }
        });
        match sound {
            Some(s) => (s.samples, s.channels, s.sample_rate),
            None => {
                let rate = self.format.output_rate();
                let frames = if self.format.sbr { 1920 } else { 960 };
                (vec![0.0; frames * 2], 2, rate)
            }
        }
    }
}

/// A unit with no sound in it.
fn silence(stereo: bool) -> &'static [u8] {
    // One long window per channel without any active bands, then the end marker.
    if stereo {
        // 001 0000 0, twice: gain 0 (8), window (11), tools (3), then 111.
        &[0x20, 0, 0, 0, 0, 0, 0x0E]
    } else {
        // 000 0000: gain 0 (8), window (11), tools (3), then 111.
        &[0x00, 0, 0, 0x07]
    }
}

impl Mp2 {
    fn decode(&mut self, frame: Option<&[u8]>) -> Option<Sound> {
        let Some(frame) = frame else {
            self.half.clear();
            return None;
        };
        let starts = frame.len() > 4 && frame[0] == 0xFF && frame[1] & 0xF6 == 0xF4;
        // The ID bit is clear for the low sampling rates.
        if starts && frame[1] & 8 == 0 && self.half.is_empty() {
            self.half = frame.to_vec();
            return None;
        }
        let whole = if self.half.is_empty() {
            frame.to_vec()
        } else {
            let mut whole = std::mem::take(&mut self.half);
            whole.extend(frame);
            whole
        };
        self.whole(&whole).or_else(|| {
            // Damaged: keep the timing with silence.
            self.decoder = None;
            Some((vec![0.0; 2304], 2, 48_000))
        })
    }

    fn whole(&mut self, frame: &[u8]) -> Option<Sound> {
        if self.decoder.is_none() {
            let mut parameters = AudioCodecParameters::new();
            parameters.for_codec(CODEC_ID_MP2);
            self.decoder = MpaDecoder::try_new(&parameters, &AudioDecoderOptions::default()).ok();
        }
        let packet = PacketRef::new(0, Timestamp::new(0), Duration::new(1152), frame);
        let sound = self.decoder.as_mut()?.decode_ref(&packet).ok()?;
        let mut samples = Vec::new();
        sound.copy_to_vec_interleaved(&mut samples);
        let spec = sound.spec();
        Some((samples, spec.channels().count() as u16, spec.rate()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daboxide_testgen::Multiplex;

    fn sound(station: u32) -> (usize, Vec<f32>) {
        let mut radio = daboxide_dab::Decoder::new();
        radio.select(Some(station));
        let mut decoder = Decoder::default();
        let events = radio.push(&Multiplex::demo().samples(2.0));
        let frames: Vec<_> = events
            .into_iter()
            .filter_map(|e| match e {
                daboxide_dab::Event::Audio(a) => Some(a),
                _ => None,
            })
            .collect();
        (
            frames.len(),
            frames.iter().flat_map(|f| decoder.decode(f)).collect(),
        )
    }

    #[test]
    fn decodes_layer_two() {
        let (frames, samples) = sound(0x1003);
        assert_eq!(samples.len(), frames * 2304);
        let middle = &samples[samples.len() / 2..][..9600];
        let loudness = middle.iter().map(|s| s * s).sum::<f32>() / middle.len() as f32;
        assert!(loudness > 1e-4, "{loudness}");
    }

    #[test]
    fn decodes_aac_with_short_frames() {
        let (frames, samples) = sound(0x1001);
        // 960 samples per channel, doubled by spectral band replication.
        assert_eq!(samples.len(), frames * 1920 * 2);
        assert!(samples.iter().all(|s| s.abs() < 1e-3));
    }

    #[test]
    fn silent_units_are_valid() {
        for stereo in [false, true] {
            for sbr in [false, true] {
                let format = AacFormat {
                    rate_48k: true,
                    sbr,
                    stereo,
                    ps: false,
                };
                let mut aac = Aac::new(format);
                let decoded = aac.decoder.decode(silence(stereo), None);
                let decoded = decoded.unwrap_or_else(|e| panic!("{format:?}: {e}"));
                assert_eq!(decoded.frames(), if sbr { 1920 } else { 960 });
            }
        }
    }

    #[test]
    fn bridges_lost_units() {
        let format = AacFormat {
            rate_48k: true,
            sbr: true,
            stereo: true,
            ps: false,
        };
        let mut decoder = Decoder::default();
        for _ in 0..5 {
            let sound = decoder.decode(&AudioFrame::Aac { format, data: None });
            assert_eq!(sound.len(), 1920 * 2);
        }
    }
}
