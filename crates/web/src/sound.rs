//! Sends the sound to browsers as AAC, which all of them can play.

use axum::body::Bytes;
use daboxide_core::{CHANNELS, Engine, RATE};
use rusty_aac::{AacEncoder, AacEncoderConfig, AdtsHeader, write_adts_header};
use std::collections::VecDeque;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

const BITRATE: u32 = 160_000;
/// Sound that a new listener gets at once, so that playback starts quickly.
const HEAD_START: usize = 100;
/// Missing sound is filled with silence after this time, which keeps browsers playing
/// while the station changes.
const GAP: Duration = Duration::from_millis(400);

/// One encoder serves everyone who listens. It only runs while someone does.
#[derive(Clone)]
pub struct Broadcast(Arc<Mutex<Shared>>);

struct Shared {
    sender: broadcast::Sender<Bytes>,
    recent: VecDeque<Bytes>,
    running: bool,
    /// Everyone who listens, each with a name chosen by their browser.
    listeners: Vec<String>,
}

/// Someone who listens, until dropped.
pub struct Listener {
    broadcast: Broadcast,
    name: String,
    pub sound: broadcast::Receiver<Bytes>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.broadcast.leave(&self.name);
    }
}

impl Broadcast {
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(Shared {
            sender: broadcast::channel(256).0,
            recent: VecDeque::new(),
            running: false,
            listeners: Vec::new(),
        })))
    }

    fn lock(&self) -> MutexGuard<'_, Shared> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ends the listener's connection as far as counting goes. Returns true if nobody
    /// else is listening.
    pub fn leave(&self, name: &str) -> bool {
        let mut shared = self.lock();
        if let Some(at) = shared.listeners.iter().position(|l| l == name) {
            shared.listeners.swap_remove(at);
        }
        shared.listeners.is_empty()
    }

    /// Returns recent sound, and everything after it.
    pub fn join(&self, engine: &Engine, name: String) -> (Vec<Bytes>, Listener) {
        let mut shared = self.lock();
        let receiver = shared.sender.subscribe();
        if !shared.running {
            shared.running = true;
            shared.recent.clear();
            let (broadcast, engine) = (self.clone(), engine.downgrade());
            let started = thread::Builder::new()
                .name("web-sound".into())
                .spawn(move || broadcast.run(&engine));
            shared.running = started.is_ok();
        }
        shared.listeners.push(name.clone());
        let listener = Listener {
            broadcast: self.clone(),
            name,
            sound: receiver,
        };
        (shared.recent.iter().cloned().collect(), listener)
    }

    fn run(&self, engine: &dyn Fn() -> Option<Engine>) {
        let Some(sound) = engine().map(|e| e.listen()) else {
            self.lock().running = false;
            return;
        };
        let mut encoder = AacEncoder::new(AacEncoderConfig {
            bitrate_bps: BITRATE,
            ..AacEncoderConfig::default()
        });
        encoder.set_streaming(true);
        let silence: Arc<[f32]> = vec![0.0; RATE as usize / 25 * usize::from(CHANNELS)].into();
        let mut heard = Instant::now();
        loop {
            let samples = match sound.recv_timeout(Duration::from_millis(40)) {
                Ok(samples) if samples.is_empty() => continue,
                Ok(samples) => {
                    heard = Instant::now();
                    samples
                }
                Err(RecvTimeoutError::Timeout) if heard.elapsed() < GAP => continue,
                // Each wait and each block of silence are 40 ms long.
                Err(RecvTimeoutError::Timeout) => silence.clone(),
                Err(RecvTimeoutError::Disconnected) => break,
            };
            if encoder.push_pcm(&samples, CHANNELS, RATE).is_err() {
                break;
            }
            while let Ok(packet) = encoder.next_packet() {
                let mut data = write_adts_header(&AdtsHeader {
                    object_type: 2,
                    sample_rate: RATE,
                    channels: CHANNELS,
                    frame_length: 7 + packet.data.len(),
                    header_len: 7,
                });
                data.extend(packet.data);
                let data = Bytes::from(data);
                let mut shared = self.lock();
                shared.recent.push_back(data.clone());
                if shared.recent.len() > HEAD_START {
                    shared.recent.pop_front();
                }
                if shared.sender.send(data).is_err() {
                    // Nobody is listening any more.
                    shared.running = false;
                    return;
                }
            }
        }
        let mut shared = self.lock();
        shared.running = false;
        // Ends all connections.
        shared.sender = broadcast::channel(256).0;
    }
}
