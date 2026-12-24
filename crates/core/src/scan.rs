//! Searches all channels for stations.

use crate::state::{Codec, StationInfo};
use daboxide_dab::channels::{CHANNELS, Channel};
use daboxide_dab::{AudioKind, Ensemble, protection::Pattern};
use std::collections::BTreeMap;

/// Frames without a signal before a channel counts as empty.
const EMPTY: u32 = 3;
/// Frames without news before a station list counts as complete.
const QUIET: u32 = 14;
/// Longest stay on one channel, in frames.
const LONGEST: u32 = 90;

pub struct Scan {
    channels: Vec<Channel>,
    index: usize,
    /// Samples from the current channel are arriving.
    tuned: bool,
    frames: u32,
    empty: u32,
    quiet: u32,
    /// Best gain search on this channel is still going on.
    pub adjusting: bool,
    snr: f32,
    /// Stations by service number, with the signal quality they were found at.
    found: BTreeMap<u32, (f32, StationInfo)>,
}

impl Scan {
    pub fn new() -> Self {
        Self {
            channels: CHANNELS.to_vec(),
            index: 0,
            tuned: false,
            frames: 0,
            empty: 0,
            quiet: 0,
            adjusting: false,
            snr: 0.0,
            found: BTreeMap::new(),
        }
    }

    pub fn channel(&self) -> Option<Channel> {
        self.channels.get(self.index).copied()
    }

    /// Channels done, channels in total and stations found.
    pub fn progress(&self) -> (usize, usize, usize) {
        (self.index, self.channels.len(), self.found.len())
    }

    pub fn tuned(&mut self) {
        self.tuned = true;
    }

    /// Notes one frame of samples: its quality, or `None` without a signal. Returns true
    /// when this channel is finished.
    pub fn frame(&mut self, snr: Option<f32>, ensemble: &Ensemble) -> bool {
        if !self.tuned {
            return false;
        }
        self.frames += 1;
        self.quiet += 1;
        match snr {
            Some(snr) => {
                self.empty = 0;
                self.snr = self.snr.max(snr);
            }
            None => self.empty += 1,
        }
        let complete = self.quiet >= QUIET
            && self.frames >= 2 * QUIET
            && ensemble
                .services
                .values()
                .all(|s| s.audio().is_none() || !s.name.is_empty());
        let done = self.empty >= EMPTY && self.snr == 0.0
            || !self.adjusting && (complete || self.empty >= 4 * EMPTY)
            || self.frames >= LONGEST;
        if done {
            self.finish(ensemble);
        }
        done
    }

    /// The station list changed, so wait for more.
    pub fn news(&mut self) {
        self.quiet = 0;
    }

    fn finish(&mut self, ensemble: &Ensemble) {
        if let Some(channel) = self.channel() {
            for station in stations(ensemble, channel.name) {
                let known = self.found.get(&station.id).map(|f| f.0);
                // The same station on several channels: keep the best reception.
                if known.is_none_or(|snr| snr < self.snr) {
                    self.found.insert(station.id, (self.snr, station));
                }
            }
        }
        self.index += 1;
        self.tuned = false;
        self.frames = 0;
        self.empty = 0;
        self.quiet = 0;
        self.adjusting = false;
        self.snr = 0.0;
    }

    pub fn into_stations(self) -> Vec<StationInfo> {
        self.found.into_values().map(|f| f.1).collect()
    }
}

/// Describes all radio stations of a multiplex.
pub fn stations(ensemble: &Ensemble, channel: &str) -> Vec<StationInfo> {
    ensemble
        .stations()
        .filter_map(|s| {
            let (sub, kind) = s.audio()?;
            let sub = ensemble.subchannels.get(&sub)?;
            Some(StationInfo {
                id: s.id,
                name: s.name.clone(),
                short_name: s.short_name.clone(),
                channel: channel.into(),
                ensemble: ensemble.name.clone(),
                codec: match kind {
                    AudioKind::Mp2 => Codec::Dab,
                    AudioKind::Aac => Codec::DabPlus,
                },
                bitrate: Pattern::for_subchannel(sub.size, sub.protection)?.bitrate,
                genre: s.programme_type.map(|p| p.0),
                protection: sub.protection.to_string(),
                ensemble_id: ensemble.id.unwrap_or_default(),
                country: ensemble.ecc.unwrap_or_default(),
            })
        })
        .collect()
}

/// Sorts by name the way people expect: ignoring case, and numbers by value.
pub fn sort(stations: &mut [StationInfo]) {
    stations.sort_by_cached_key(|s| (key(&s.name), s.id));
}

fn key(name: &str) -> Vec<(u64, String)> {
    let mut parts: Vec<(u64, String)> = Vec::new();
    let mut digits = false;
    for c in name.to_lowercase().chars() {
        if parts.is_empty() || c.is_ascii_digit() != digits {
            digits = c.is_ascii_digit();
            parts.push((if digits { 0 } else { u64::MAX }, String::new()));
        }
        if let Some((number, text)) = parts.last_mut() {
            match c.to_digit(10).filter(|_| digits) {
                Some(d) => {
                    *number = number
                        .saturating_mul(10)
                        .saturating_add(d.into())
                        .min(u64::MAX - 1)
                }
                None => text.push(c),
            }
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_naturally() {
        let mut names = [
            "radio 10",
            "Beats",
            "Radio 9",
            "80s80s",
            "ANTENNE",
            "95.5 Charivari",
        ];
        names.sort_by_cached_key(|n| key(n));
        assert_eq!(
            names,
            [
                "80s80s",
                "95.5 Charivari",
                "ANTENNE",
                "Beats",
                "Radio 9",
                "radio 10"
            ]
        );
    }
}
