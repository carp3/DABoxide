//! What the interfaces show, and what they let people change.

use crate::pictures::PictureSource;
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
    /// Number of the multiplex and its extended country code, or 0 if not known.
    #[serde(default)]
    pub ensemble_id: u16,
    #[serde(default)]
    pub country: u8,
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
    /// The stations played last, newest first.
    pub recent: Arc<Vec<u32>>,
    /// The best picture of each station, by station number.
    #[serde(skip)]
    pub logos: Arc<BTreeMap<u32, Arc<Image>>>,
    /// Where these pictures come from.
    #[serde(skip)]
    pub logo_sources: Arc<BTreeMap<u32, PictureSource>>,
    /// Stations whose logo should be looked up online. Empty unless that is allowed.
    #[serde(skip)]
    pub logos_wanted: Arc<Vec<u32>>,
    pub volume: u8,
    pub muted: bool,
    pub scan: Option<ScanProgress>,
    pub receiver: Receiver,
    /// The radio plays in web browsers, not on this computer's speakers.
    pub in_browser: bool,
    #[serde(skip)]
    pub web: WebStatus,
    #[serde(skip)]
    pub preferences: Preferences,
}

/// What the web server is doing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum WebStatus {
    #[default]
    Off,
    /// Reachable at this address, such as `http://192.168.1.5:8642`.
    Running(String),
    /// Another program uses the port.
    PortBusy(u16),
    /// The port needs administrator rights.
    PortReserved(u16),
    Failed,
}

/// Stands in for a missing logo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tile {
    /// One or two characters.
    pub initials: String,
    /// Background as red, green and blue. White text is readable on it.
    pub colour: [u8; 3],
}

impl Tile {
    /// All background colours.
    pub const COLOURS: [[u8; 3]; 8] = [
        [0xB4, 0x53, 0x09],
        [0x0F, 0x76, 0x6E],
        [0x1D, 0x4E, 0xD8],
        [0x9D, 0x17, 0x4D],
        [0x4D, 0x7C, 0x0F],
        [0x6D, 0x28, 0xD9],
        [0x0E, 0x74, 0x90],
        [0xB9, 0x1C, 0x1C],
    ];
}

impl StationInfo {
    #[must_use]
    pub fn tile(&self) -> Tile {
        let words: Vec<&str> = self
            .name
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        let initials: String = match words[..] {
            [] => "?".into(),
            // Numbers are more telling than their first digit.
            [first, ..] if first.starts_with(|c: char| c.is_ascii_digit()) => {
                let digits = first.chars().take_while(char::is_ascii_digit).count();
                first[..if digits > 3 { 2 } else { digits }].into()
            }
            [only] => only.chars().take(2).collect(),
            [first, second, ..] => first
                .chars()
                .take(1)
                .chain(second.chars().take(1))
                .collect(),
        };
        let mix = self.id.wrapping_mul(0x9E37_79B1) >> 29;
        Tile {
            initials: initials.to_uppercase(),
            colour: Tile::COLOURS[mix as usize],
        }
    }

    /// The channel's frequency in Hz.
    #[must_use]
    pub fn frequency(&self) -> Option<u32> {
        daboxide_dab::channels::by_name(&self.channel).map(|c| c.hz)
    }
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

    /// True while the radio is, or is trying to be, playing on this computer's speakers.
    #[must_use]
    pub fn is_here(&self) -> bool {
        self.is_on() && !self.in_browser
    }

    /// The slideshow image, or else the station's picture.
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
    /// Look up missing logos through RadioDNS. Everything else works without internet.
    pub online_logos: bool,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_have_telling_initials() {
        let initials = |name: &str| {
            let station = StationInfo {
                id: 1,
                name: name.into(),
                short_name: String::new(),
                channel: "11D".into(),
                ensemble: String::new(),
                codec: Codec::DabPlus,
                bitrate: 96,
                genre: None,
                protection: String::new(),
                ensemble_id: 0,
                country: 0,
            };
            assert_eq!(station.frequency(), Some(222_064_000));
            station.tile().initials
        };
        assert_eq!(initials("BAYERN 3"), "B3");
        assert_eq!(initials("egoFM"), "EG");
        assert_eq!(initials("80s80s"), "80");
        assert_eq!(initials("106.4 TOP FM"), "106");
        assert_eq!(initials("8090er OLDIE ANT"), "80");
        assert_eq!(initials("MKR-Kirchenradio"), "MK");
        assert_eq!(initials("Ελληνικός"), "ΕΛ");
        assert_eq!(initials(""), "?");
    }
}
