//! Plays sound on the computer's current output device.

use crate::resample::Resampler;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Sample rate used throughout the engine.
pub const RATE: u32 = 48_000;
/// Channels used throughout the engine.
pub const CHANNELS: u16 = 2;

/// Sound collected before playback starts, in frames.
const TARGET: usize = RATE as usize * 6 / 10;
const MOST: usize = RATE as usize * 3;

#[derive(Default)]
struct Buffer {
    frames: VecDeque<[f32; 2]>,
    /// Enough sound was collected and is being played.
    running: bool,
    volume: f32,
    /// Volume of the last frame, which moves gradually to avoid clicks.
    current: f32,
    /// Average fill level, used to follow the transmitter's clock.
    level: f32,
    resampler: Resampler,
}

impl Buffer {
    fn next(&mut self, step: f64) -> [f32; 2] {
        let wanted = if self.running { self.volume } else { 0.0 };
        self.current += (wanted - self.current) * 0.002;
        if !self.running {
            return [0.0; 2];
        }
        let Self {
            frames, resampler, ..
        } = self;
        match resampler.next(step, || frames.pop_front()) {
            Some(frame) => frame.map(|s| s * self.current),
            None => {
                self.running = false;
                self.current = 0.0;
                [0.0; 2]
            }
        }
    }
}

/// The loudspeaker, or nothing at all on a computer without one.
pub struct Output {
    buffer: Arc<Mutex<Buffer>>,
    stream: Option<cpal::Stream>,
    broken: Arc<AtomicBool>,
    retry: Instant,
    enabled: bool,
}

fn lock(buffer: &Mutex<Buffer>) -> MutexGuard<'_, Buffer> {
    buffer
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Output {
    /// With `enabled` false no sound device is ever opened.
    pub fn new(enabled: bool) -> Self {
        Self {
            buffer: Arc::default(),
            stream: None,
            broken: Arc::default(),
            retry: Instant::now(),
            enabled,
        }
    }

    /// Opens the device if needed, for example after headphones were plugged in.
    /// Returns false when there is no working sound device.
    pub fn keep_open(&mut self) -> bool {
        if !self.enabled {
            return true;
        }
        if self.broken.swap(false, Ordering::Relaxed) {
            self.stream = None;
        }
        if self.stream.is_none() && Instant::now() >= self.retry {
            self.stream = self.open();
            self.retry = Instant::now() + Duration::from_secs(2);
        }
        self.stream.is_some()
    }

    pub fn close(&mut self) {
        self.stream = None;
        self.clear();
        self.retry = Instant::now();
    }

    fn open(&self) -> Option<cpal::Stream> {
        let device = cpal::default_host().default_output_device()?;
        let config = device.default_output_config().ok()?;
        let format = config.sample_format();
        let config: cpal::StreamConfig = config.into();
        let stream = match format {
            SampleFormat::F32 => self.build::<f32>(&device, config),
            SampleFormat::I16 => self.build::<i16>(&device, config),
            SampleFormat::I32 => self.build::<i32>(&device, config),
            SampleFormat::U16 => self.build::<u16>(&device, config),
            SampleFormat::U8 => self.build::<u8>(&device, config),
            SampleFormat::F64 => self.build::<f64>(&device, config),
            _ => None,
        }?;
        stream.play().ok()?;
        Some(stream)
    }

    fn build<T>(&self, device: &cpal::Device, config: cpal::StreamConfig) -> Option<cpal::Stream>
    where
        T: SizedSample + FromSample<f32>,
    {
        let buffer = self.buffer.clone();
        let broken = self.broken.clone();
        let channels = usize::from(config.channels).max(1);
        let base = f64::from(RATE) / f64::from(config.sample_rate);
        device
            .build_output_stream(
                config,
                move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
                    let mut b = lock(&buffer);
                    // Play up to 0.2 % faster or slower to keep the buffer half full,
                    // because the transmitter's clock differs from the sound card's.
                    let level = b.frames.len() as f32;
                    b.level += (level - b.level) * 0.01;
                    let error = (b.level - TARGET as f32) / TARGET as f32;
                    let step = base * (1.0 + 0.002 * f64::from(error.clamp(-1.0, 1.0)));
                    for frame in out.chunks_mut(channels) {
                        let [left, right] = b.next(step);
                        if channels == 1 {
                            frame[0] = T::from_sample(0.5 * (left + right));
                            continue;
                        }
                        frame.fill(T::EQUILIBRIUM);
                        frame[0] = T::from_sample(left);
                        frame[1] = T::from_sample(right);
                    }
                },
                move |e: cpal::Error| {
                    if !matches!(e.kind(), ErrorKind::Xrun | ErrorKind::RealtimeDenied) {
                        broken.store(true, Ordering::Relaxed);
                    }
                },
                None,
            )
            .ok()
    }

    /// Adds interleaved stereo sound.
    pub fn push(&self, samples: &[f32]) {
        if self.stream.is_none() {
            return;
        }
        let mut b = lock(&self.buffer);
        b.frames
            .extend(samples.chunks_exact(2).map(|f| [f[0], f[1]]));
        if b.frames.len() > MOST {
            let extra = b.frames.len() - TARGET;
            b.frames.drain(..extra);
        }
        if !b.running && b.frames.len() >= TARGET {
            b.running = true;
            b.level = b.frames.len() as f32;
        }
    }

    pub fn clear(&self) {
        let mut b = lock(&self.buffer);
        b.frames.clear();
        b.running = false;
        b.current = 0.0;
    }

    /// `volume` is 0 to 100.
    pub fn set_volume(&self, volume: u8, muted: bool) {
        // Loudness is perceived roughly as the square root of amplitude.
        let v = f32::from(volume.min(100)) / 100.0;
        lock(&self.buffer).volume = if muted { 0.0 } else { v * v };
    }

    /// True while sound is coming out, or would be if there was a device.
    pub fn is_running(&self) -> bool {
        self.stream.is_none() || lock(&self.buffer).running
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_volume_changes_nothing() {
        let mut buffer = Buffer {
            running: true,
            volume: 1.0,
            ..Buffer::default()
        };
        buffer.frames.extend([[0.5, -0.5]; 9000]);
        let last = (0..8000).map(|_| buffer.next(1.0)).last().unwrap();
        assert!(
            (last[0] - 0.5).abs() < 0.001 && (last[1] + 0.5).abs() < 0.001,
            "{last:?}"
        );
    }
}
