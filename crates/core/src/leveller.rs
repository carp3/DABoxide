//! Makes all stations equally loud.
//!
//! Broadcasters differ by more than 6 dB, and most are quieter than what people are used
//! to from other apps. The loudness is measured as in ITU-R BS.1770 over a long time, so
//! that the music keeps its dynamics. A limiter catches the peaks.

use crate::output::RATE;
use std::collections::VecDeque;

/// Wanted loudness in LUFS.
const TARGET: f32 = -12.0;
/// Assumed for a station until it was measured.
const EXPECTED: f32 = -16.0;
/// How many seconds of sound the assumption is worth.
const TRUST: f32 = 3.0;
/// Seconds over which the loudness is averaged.
const MEMORY: f32 = 30.0;
const MOST_BOOST: f32 = 9.0;
const MOST_CUT: f32 = 6.0;
/// Anything quieter is a pause and does not count.
const SILENCE: f32 = -50.0;
/// Highest peak.
const CEILING: f32 = 0.89;
/// Frames by which the limiter sees peaks in advance, 3 ms.
const AHEAD: usize = 144;

/// Two filter stages that imitate how loud frequencies seem to people.
#[derive(Default, Clone, Copy)]
struct Weighting([[f64; 2]; 2]);

impl Weighting {
    fn filter(&mut self, sample: f32) -> f64 {
        const STAGES: [[f64; 5]; 2] = [
            [
                1.535_124_859_586_97,
                -2.691_696_189_406_38,
                1.198_392_810_852_85,
                -1.690_659_293_182_41,
                0.732_480_774_215_85,
            ],
            [1.0, -2.0, 1.0, -1.990_047_454_833_98, 0.990_072_250_366_21],
        ];
        let mut x = f64::from(sample);
        for (state, [b0, b1, b2, a1, a2]) in self.0.iter_mut().zip(STAGES) {
            let y = b0 * x + state[0];
            state[0] = b1 * x - a1 * y + state[1];
            state[1] = b2 * x - a2 * y;
            x = y;
        }
        x
    }
}

pub struct Leveller {
    weighting: [Weighting; 2],
    /// Average power of the weighted sound, and the seconds it stands for.
    power: f32,
    seconds: f32,
    gain: f32,
    waiting: VecDeque<[f32; 2]>,
    /// The limiter's gain, and the one it is heading for.
    limit: f32,
    wanted: f32,
    hold: usize,
}

fn power(loudness: f32) -> f32 {
    10f32.powf((loudness + 0.691) / 10.0)
}

fn loudness(power: f32) -> f32 {
    10.0 * power.max(1e-12).log10() - 0.691
}

impl Default for Leveller {
    fn default() -> Self {
        Self {
            weighting: Default::default(),
            power: power(EXPECTED),
            seconds: TRUST,
            gain: 10f32.powf((TARGET - EXPECTED) / 20.0),
            waiting: VecDeque::new(),
            limit: 1.0,
            wanted: 1.0,
            hold: 0,
        }
    }
}

impl Leveller {
    /// Adjusts a block of interleaved stereo.
    pub fn process(&mut self, samples: &mut [f32]) {
        let frames = samples.len() / 2;
        if frames == 0 {
            return;
        }
        let mut sum = 0.0;
        for frame in samples.chunks_exact(2) {
            for (filter, &s) in self.weighting.iter_mut().zip(frame) {
                sum += filter.filter(s).powi(2);
            }
        }
        let block = (sum / frames as f64) as f32;
        // Quiet passages do not make a station quieter.
        if loudness(block) > SILENCE && loudness(block) > loudness(self.power) - 12.0 {
            let seconds = frames as f32 / RATE as f32;
            self.seconds = (self.seconds + seconds).min(MEMORY);
            self.power += (block - self.power) * (seconds / self.seconds);
        }
        let boost = (TARGET - loudness(self.power)).clamp(-MOST_CUT, MOST_BOOST);
        let goal = 10f32.powf(boost / 20.0);
        for frame in samples.chunks_exact_mut(2) {
            self.gain += (goal - self.gain) / RATE as f32;
            let [left, right] = self.limit([frame[0] * self.gain, frame[1] * self.gain]);
            frame[0] = left;
            frame[1] = right;
        }
    }

    fn limit(&mut self, frame: [f32; 2]) -> [f32; 2] {
        self.waiting.push_back(frame);
        let peak = frame[0].abs().max(frame[1].abs());
        let needed = if peak > CEILING { CEILING / peak } else { 1.0 };
        if needed <= self.wanted {
            self.wanted = needed;
            self.hold = AHEAD;
        } else if self.hold > 0 {
            self.hold -= 1;
        } else {
            // Recover over about 0.2 seconds.
            self.wanted += (needed - self.wanted) * 0.0001;
        }
        // Fast enough to be there when the peak comes out.
        self.limit += (self.wanted - self.limit) * (6.0 / AHEAD as f32);
        if self.waiting.len() <= AHEAD {
            return [0.0; 2];
        }
        let out = self.waiting.pop_front().unwrap_or_default();
        out.map(|s| (s * self.limit).clamp(-1.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Levels a tone with short peaks, and returns the final loudness and highest peak.
    fn level(amplitude: f32) -> (f32, f32) {
        let mut leveller = Leveller::default();
        let mut weighting = Weighting::default();
        let (mut sum, mut count, mut peak) = (0.0, 0, 0f32);
        for block in 0..1000 {
            let mut samples: Vec<f32> = (0..1920)
                .flat_map(|n| {
                    let t = (block * 1920 + n) as f32 / RATE as f32;
                    let accent = if t % 1.0 < 0.01 { 3.0 } else { 1.0 };
                    [(t.fract() * 997.0 * std::f32::consts::TAU).sin() * amplitude * accent; 2]
                })
                .collect();
            leveller.process(&mut samples);
            peak = samples.iter().fold(peak, |p, s| p.max(s.abs()));
            if block >= 800 {
                for frame in samples.chunks_exact(2) {
                    sum += 2.0 * weighting.filter(frame[0]).powi(2);
                    count += 1;
                }
            }
        }
        (loudness((sum / f64::from(count)) as f32), peak)
    }

    #[test]
    fn stations_become_equally_loud() {
        for amplitude in [0.09, 0.15, 0.3] {
            let (loudness, peak) = level(amplitude);
            assert!((loudness - TARGET).abs() < 1.0, "{amplitude}: {loudness}");
            assert!(peak < 0.93, "{amplitude}: {peak}");
        }
        // Very quiet sound is raised, but not without limit.
        let (loudness, _) = level(0.05);
        assert!((-19.0..-15.0).contains(&loudness), "{loudness}");
    }

    #[test]
    fn pauses_do_not_raise_the_volume() {
        let mut leveller = Leveller::default();
        let before = leveller.gain;
        for _ in 0..500 {
            leveller.process(&mut [0.0005; 3840]);
        }
        assert!((leveller.gain - before).abs() < 0.01);
    }
}
