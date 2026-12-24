//! What the interfaces show, and what they let people change.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A station found by a scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StationInfo {
    /// The service number, unique for each station.
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub short_name: String,
    /// Channel name, such as 11D.
    pub channel: String,
    /// Name of the multiplex.
    pub ensemble: String,
    pub codec: Codec,
    /// Data rate in kbit/s.
    pub bitrate: u16,
    /// Programme type number (0 to 31).
    #[serde(default)]
    pub genre: Option<u8>,
    #[serde(default)]
    pub protection: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Codec {
    Dab,
    DabPlus,
}

impl Codec {
    /// The name as printed on radios.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Dab => "DAB",
            Self::DabPlus => "DAB+",
        }
    }
}

/// What the radio is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    #[default]
    Stopped,
    /// Opening the receiver, tuning or filling the audio buffer.
    Connecting,
    Playing,
    /// Wants to play, but the station cannot be received right now.
    NoSignal,
    Scanning,
}

/// Something the listener should know about, or has to solve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Problem {
    /// No USB stick is connected.
    NoReceiver,
    /// Another program is using the stick.
    ReceiverBusy,
    /// Linux: the user may not access the stick yet.
    Permission,
    /// Windows: the stick has no usable driver yet.
    DriverMissing,
    /// The stick was found but its tuner chip is unknown.
    UnknownTuner,
    /// The stick was unplugged or stopped responding.
    ReceiverLost,
    /// The network receiver does not answer.
    NetworkReceiver,
    /// Part of the installation is missing.
    Installation,
    /// Sound cannot be played on this computer.
    AudioOutput,
    /// The scan found no stations.
    NothingFound,
}

impl Problem {
    /// The translation key of its title. The explanation's key ends in `-text`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::NoReceiver => "problem-no-receiver",
            Self::ReceiverBusy => "problem-receiver-busy",
            Self::Permission => "problem-permission",
            Self::DriverMissing => "problem-driver-missing",
            Self::UnknownTuner => "problem-unknown-tuner",
            Self::ReceiverLost => "problem-receiver-lost",
            Self::NetworkReceiver => "problem-network-receiver",
            Self::Installation => "problem-installation",
            Self::AudioOutput => "problem-audio-output",
            Self::NothingFound => "problem-nothing-found",
        }
    }
}

/// Reception in words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Quality {
    #[default]
    None,
    Poor,
    Fair,
    Good,
}

impl Quality {
    /// The translation key of its description.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::None => "signal-none",
            Self::Poor => "signal-poor",
            Self::Fair => "signal-fair",
            Self::Good => "signal-good",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Signal {
    pub quality: Quality,
    /// Position for a meter, 0 to 1.
    pub meter: f32,
    /// Signal to noise ratio in dB.
    pub snr: f32,
    /// Tuning error in Hz.
    pub offset: f32,
    /// Input level relative to full scale, in dB.
    pub level: f32,
    /// Share of audio frames received intact during the last seconds, 0 to 1.
    pub intact: f32,
    /// Tuner gain in tenths of a dB.
    pub gain: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanProgress {
    pub channel: String,
    pub done: usize,
    pub total: usize,
    pub found: usize,
}

/// The connected receiver.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Receiver {
    pub connected: bool,
    pub name: String,
    /// Name of the tuner chip, once it has been used.
    pub tuner: String,
    /// All connected sticks, as (serial number, name).
    pub available: Vec<(String, String)>,
}

/// An image received over the air.
#[derive(Clone, PartialEq, Eq)]
pub struct Image {
    /// Changes whenever the content does.
    pub id: u64,
    pub mime: &'static str,
    pub data: Vec<u8>,
}

impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Image({}, {} bytes)", self.mime, self.data.len())
    }
}

/// Everything an interface needs to draw itself.
#[derive(Debug, Clone, Default, Serialize)]
pub struct State {
    pub phase: Phase,
    pub problem: Option<Problem>,
    /// The chosen station, playing or not.
    pub station: Option<u32>,
    pub text: String,
    pub title: Option<String>,
    pub artist: Option<String>,
    #[serde(skip)]
    pub image: Option<Arc<Image>>,
    pub signal: Signal,
    /// All known stations in alphabetical order.
    pub stations: Arc<Vec<StationInfo>>,
    pub favourites: Arc<Vec<u32>>,
    #[serde(skip)]
    pub logos: Arc<BTreeMap<u32, Arc<Image>>>,
    pub volume: u8,
    pub muted: bool,
    pub scan: Option<ScanProgress>,
    pub receiver: Receiver,
    #[serde(skip)]
    pub preferences: Preferences,
}

impl State {
    /// Details of the chosen station.
    #[must_use]
    pub fn current(&self) -> Option<&StationInfo> {
        self.station.and_then(|id| self.find(id))
    }

    #[must_use]
    pub fn find(&self, id: u32) -> Option<&StationInfo> {
        self.stations.iter().find(|s| s.id == id)
    }

    #[must_use]
    pub fn is_favourite(&self, id: u32) -> bool {
        self.favourites.contains(&id)
    }

    /// Favourite stations, or all of them while there are no favourites.
    #[must_use]
    pub fn shortlist(&self) -> Vec<&StationInfo> {
        if self.favourites.is_empty() {
            return self.stations.iter().collect();
        }
        self.favourites
            .iter()
            .filter_map(|&id| self.find(id))
            .collect()
    }

    /// True while the radio is, or is trying to be, playing.
    #[must_use]
    pub fn is_on(&self) -> bool {
        matches!(
            self.phase,
            Phase::Connecting | Phase::Playing | Phase::NoSignal
        )
    }

    /// The slideshow image, or else the station's logo.
    #[must_use]
    pub fn artwork(&self) -> Option<&Arc<Image>> {
        self.image
            .as_ref()
            .or_else(|| self.logos.get(&self.station?))
    }
}

/// Settings that people can change. Unknown or missing fields use the defaults.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Language code, or `None` to follow the system.
    pub language: Option<String>,
    pub appearance: Appearance,
    pub receiver: ReceiverChoice,
    /// Quit when the window is closed, instead of staying in the background.
    pub quit_on_close: bool,
    /// The hint about running in the background has been shown.
    pub background_hint_shown: bool,
    pub web: WebPreferences,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

/// Which receiver to use.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReceiverChoice {
    /// The first USB stick found.
    #[default]
    Automatic,
    /// The USB stick with this serial number.
    Usb(String),
    /// An `rtl_tcp` server, as host and port.
    Network(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebPreferences {
    pub enabled: bool,
    pub port: u16,
    /// Reachable from other devices, not only from this computer.
    pub network: bool,
    /// Empty for none.
    pub password: String,
}

impl Default for WebPreferences {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 8642,
            network: false,
            password: String::new(),
        }
    }
}
