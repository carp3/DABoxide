//! Turns raw samples into soft bits: synchronisation and OFDM demodulation.

use crate::fic::FicDecoder;
use crate::tables::{
    CARRIER_ORDER, CARRIERS, FFT, FRAME, GUARD, NULL, SYMBOL, SYMBOL_BITS, SYMBOLS,
};
use rustfft::{
    Fft, FftPlanner,
    num_complex::{Complex32, Complex64},
};
use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::sync::Arc;

/// Samples needed after the start of a frame's first symbol.
const SPAN: usize = SYMBOLS * SYMBOL;
/// How far the frame start may move between frames, in samples.
const TRACK: usize = 60;
/// Take each symbol this many samples before the end of its guard interval.
const EARLY: usize = 60;
/// Correlation quality below which there is no DAB signal.
const MIN_QUALITY: f32 = 0.1;
/// Largest tuning error looked for, in carriers of 1 kHz.
const MAX_SHIFT: i32 = 60;

/// One demodulated transmission frame.
pub struct Frame {
    /// Soft bits of the 75 data symbols, positive meaning 0.
    pub soft: Vec<f32>,
    /// Correctly received fast information blocks, without their checksum.
    pub fibs: Vec<[u8; 30]>,
    /// Signal to noise ratio in dB.
    pub snr: f32,
    /// Tuning error in Hz.
    pub offset: f32,
    /// Average input level relative to full scale, in dB.
    pub level: f32,
    /// False when samples were lost before this frame, so interleaving must restart.
    pub continuous: bool,
}

/// What the demodulator found in the samples so far.
pub enum Output {
    Frame(Box<Frame>),
    /// No DAB signal in roughly one frame's worth of samples.
    Nothing {
        level: f32,
    },
}

struct Timing {
    start: usize,
    /// Fine frequency error in carriers, continuous between frames.
    offset: f32,
    quality: f32,
}

struct Lock {
    timing: Timing,
    shift: i32,
    /// Phase change per carrier and symbol caused by the sample clock error.
    slope: f32,
    bad_sync: u32,
    bad_fic: u32,
    fresh: bool,
}

/// Streaming demodulator: feed it samples and collect frames.
pub struct Demodulator {
    samples: Vec<Complex32>,
    mean: Complex32,
    lock: Option<Lock>,
    /// Tuning error found last time, tried first after losing the signal.
    hint: Option<i32>,
    searches: u32,
    fft: Arc<dyn Fft<f32>>,
    scratch: Vec<Complex32>,
    spectrum: Vec<Complex32>,
    average: Vec<f32>,
    square: Vec<f32>,
    fic: FicDecoder,
    out: VecDeque<Output>,
}

impl Default for Demodulator {
    fn default() -> Self {
        Self::new()
    }
}

impl Demodulator {
    #[must_use]
    pub fn new() -> Self {
        let fft = FftPlanner::new().plan_fft_forward(FFT);
        Self {
            samples: Vec::with_capacity(4 * FRAME),
            mean: Complex32::default(),
            lock: None,
            hint: None,
            searches: 0,
            scratch: vec![Complex32::default(); fft.get_inplace_scratch_len()],
            fft,
            spectrum: vec![Complex32::default(); SYMBOLS * FFT],
            average: Vec::new(),
            square: Vec::new(),
            fic: FicDecoder::default(),
            out: VecDeque::new(),
        }
    }

    /// Forgets the current signal, for example after changing channel. The tuning error
    /// of the stick is remembered.
    pub fn reset(&mut self) {
        self.samples.clear();
        self.unlock();
        self.searches = 0;
    }

    fn unlock(&mut self) {
        self.lock = None;
        self.average.clear();
        self.square.clear();
    }

    /// Adds unsigned 8-bit I/Q samples and processes every complete frame.
    pub fn push(&mut self, iq: &[u8]) {
        let first = self.samples.len();
        self.samples.extend(
            iq.chunks_exact(2)
                .map(|p| Complex32::new(f32::from(p[0]) - 127.5, f32::from(p[1]) - 127.5)),
        );
        // Remove the stick's constant offset.
        for block in self.samples[first..].chunks_mut(8192) {
            let mean = block.iter().sum::<Complex32>() / block.len() as f32;
            self.mean += (mean - self.mean) * 0.05;
            block.iter_mut().for_each(|x| *x -= self.mean);
        }
        while self.step() {}
    }

    /// Takes the next result, if there is one.
    pub fn take(&mut self) -> Option<Output> {
        self.out.pop_front()
    }

    fn step(&mut self) -> bool {
        if self.lock.is_none() {
            return self.acquire();
        }
        let need = |l: &Lock| l.timing.start + TRACK + SPAN + FFT;
        if self
            .lock
            .as_ref()
            .is_none_or(|l| self.samples.len() < need(l))
        {
            return false;
        }
        let Some(mut lock) = self.lock.take() else {
            return false;
        };
        let now = follow(&self.samples, &lock.timing);
        if now.quality < MIN_QUALITY {
            lock.bad_sync += 1;
        } else {
            lock.bad_sync = 0;
            lock.timing = now;
        }
        if lock.bad_sync > 3 || lock.bad_fic > 8 {
            self.unlock();
            return true;
        }
        let frame = self.demodulate(&mut lock);
        self.out.push_back(Output::Frame(Box::new(frame)));
        // Keep a margin before the next frame so its start can move either way.
        let next = lock.timing.start + FRAME;
        let drop = (next - 2 * TRACK).min(self.samples.len());
        self.samples.drain(..drop);
        lock.timing.start = next - drop;
        self.lock = Some(lock);
        true
    }

    /// Looks for a frame start and the tuning error. Returns true if it made progress.
    fn acquire(&mut self) -> bool {
        if self.samples.len() < 3 * FRAME + SPAN {
            return false;
        }
        let timing = find_gap(&self.samples);
        let mut found = None;
        if timing.quality >= MIN_QUALITY {
            self.load(&timing, 4);
            // Searching everything is slow, so do it less often while nothing is found.
            let wide = self.searches < 4 || self.searches.is_multiple_of(8);
            found = self.find_shift(if wide { MAX_SHIFT } else { 3 });
            self.searches += 1;
        }
        if let Some(shift) = found {
            self.hint = Some(shift);
            self.searches = 0;
            self.lock = Some(Lock {
                timing,
                shift,
                slope: 0.0,
                bad_sync: 0,
                bad_fic: 0,
                fresh: true,
            });
        } else {
            let level = level(&self.samples[..FRAME]);
            self.out.push_back(Output::Nothing { level });
            self.samples.drain(..FRAME);
        }
        true
    }

    /// Fourier transforms the first `count` symbols of a frame.
    fn load(&mut self, timing: &Timing, count: usize) {
        let step = -TAU * timing.offset / FFT as f32;
        for (l, out) in self.spectrum.chunks_exact_mut(FFT).take(count).enumerate() {
            let from = l * SYMBOL + GUARD - EARLY;
            let turn = Complex32::from_polar(1.0, step);
            let mut phase = Complex32::from_polar(1.0, (step * from as f32) % TAU);
            let input = &self.samples[timing.start + from..][..FFT];
            for (o, &x) in out.iter_mut().zip(input) {
                *o = x * phase;
                phase *= turn;
            }
            self.fft.process_with_scratch(out, &mut self.scratch);
        }
    }

    /// Finds the whole-carrier tuning error: the one that gives valid checksums.
    fn find_shift(&mut self, range: i32) -> Option<i32> {
        let hint = self.hint.unwrap_or(0);
        let mut order: Vec<i32> = (-MAX_SHIFT..=MAX_SHIFT).collect();
        order.sort_by_key(|s| (s - hint).abs());
        let mut soft = vec![0f32; 3 * SYMBOL_BITS];
        order
            .into_iter()
            .filter(|s| (s - hint).abs() <= range)
            .find(|&shift| {
                for (l, out) in soft.chunks_exact_mut(SYMBOL_BITS).enumerate() {
                    let (a, b) = (&self.spectrum[l * FFT..], &self.spectrum[(l + 1) * FFT..]);
                    let turn = shift_turn(shift);
                    let (re, im) = out.split_at_mut(CARRIERS);
                    for (n, &c) in CARRIER_ORDER.iter().enumerate() {
                        let i = (c + shift).rem_euclid(FFT as i32) as usize;
                        let z = b[i] * a[i].conj() * turn;
                        (re[n], im[n]) = (z.re, z.im);
                    }
                    normalise(out);
                }
                self.fic.decode(&soft).len() >= 2
            })
    }

    fn demodulate(&mut self, lock: &mut Lock) -> Frame {
        self.load(&lock.timing, SYMBOLS);
        let turn = shift_turn(lock.shift);
        // Per-carrier rotation that undoes the sample clock error.
        let fix: Vec<Complex32> = CARRIER_ORDER
            .iter()
            .map(|&c| turn * Complex32::from_polar(1.0, -lock.slope * c as f32))
            .collect();
        let bins: Vec<usize> = CARRIER_ORDER
            .iter()
            .map(|&c| (c + lock.shift).rem_euclid(FFT as i32) as usize)
            .collect();

        let mut soft = vec![0f32; (SYMBOLS - 1) * SYMBOL_BITS];
        let mut fourth = vec![Complex32::default(); 2 * CARRIERS + 1];
        for (l, out) in soft.chunks_exact_mut(SYMBOL_BITS).enumerate() {
            let (a, b) = (&self.spectrum[l * FFT..], &self.spectrum[(l + 1) * FFT..]);
            let (re, im) = out.split_at_mut(CARRIERS);
            for n in 0..CARRIERS {
                let z = b[bins[n]] * a[bins[n]].conj() * fix[n];
                (re[n], im[n]) = (z.re, z.im);
                // The fourth power removes the data and leaves four times the phase error.
                let size = z.norm_sqr();
                if size > 0.0 {
                    let square = z * z / size;
                    fourth[(CARRIER_ORDER[n] + CARRIERS as i32) as usize] -= square * square;
                }
            }
        }
        self.refine(&mut soft, &bins, &fix);
        normalise(&mut soft);
        let snr = self.weigh(&mut soft);

        const LAG: usize = 64;
        let tilt: Complex32 = (0..fourth.len() - LAG)
            .map(|k| fourth[k + LAG] * fourth[k].conj())
            .sum();
        let gain = if lock.fresh { 1.0 } else { 0.25 };
        lock.slope = (lock.slope + gain * tilt.arg() / (4.0 * LAG as f32)).clamp(-1e-3, 1e-3);

        let fibs = self.fic.decode(&soft[..3 * SYMBOL_BITS]);
        lock.bad_fic = if fibs.is_empty() { lock.bad_fic + 1 } else { 0 };
        let start = lock.timing.start;
        let continuous = !std::mem::replace(&mut lock.fresh, false);
        Frame {
            soft,
            fibs,
            snr,
            offset: (lock.shift as f32 + lock.timing.offset) * 1000.0,
            level: level(&self.samples[start..start + SPAN]),
            continuous,
        }
    }

    /// Repeats the comparison of neighbouring symbols with less noisy references.
    ///
    /// Each symbol is only as good a reference as its own noise allows. Once the data is
    /// roughly known it can be removed, so that several symbols add up to a better one:
    /// earlier symbols for the reference, later ones for the symbol itself.
    fn refine(&self, soft: &mut [f32], bins: &[usize], fix: &[Complex32]) {
        const COUNT: usize = SYMBOLS - 1;
        /// Weight of each further symbol. Measured on weak recordings: more is worse,
        /// because reception changes and wrong guesses spread.
        const KEEP: f32 = 0.3;
        let mut y = [Complex32::default(); SYMBOLS];
        let mut ahead = [Complex32::default(); SYMBOLS];
        for n in 0..CARRIERS {
            let mut turn = Complex32::new(1.0, 0.0);
            for (l, v) in y.iter_mut().enumerate() {
                *v = self.spectrum[l * FFT + bins[n]] * turn;
                turn *= fix[n];
            }
            let (mut sum, mut square) = (0.0, 0.0);
            for l in 0..COUNT {
                for i in [l * SYMBOL_BITS + n, l * SYMBOL_BITS + CARRIERS + n] {
                    sum += soft[i].abs();
                    square += soft[i] * soft[i];
                }
            }
            let mean = sum / (2 * COUNT) as f32;
            let variance = (square / (2 * COUNT) as f32 - mean * mean).max(1e-3 * mean * mean);
            let trust = mean / variance.max(1e-9);
            // The data as far as it is certain: between 0 and a full QPSK step.
            let step = |re: f32, im: f32| {
                let part = |v: f32| (v * trust).clamp(-1.0, 1.0) * std::f32::consts::FRAC_1_SQRT_2;
                Complex32::new(part(re), part(im)) * KEEP
            };
            ahead[COUNT] = y[COUNT];
            for l in (1..COUNT).rev() {
                let i = l * SYMBOL_BITS + n;
                ahead[l] = y[l] + ahead[l + 1] * step(soft[i], soft[i + CARRIERS]).conj();
            }
            let mut behind = y[0];
            for l in 0..COUNT {
                let i = l * SYMBOL_BITS + n;
                let z = ahead[l + 1] * behind.conj();
                behind = y[l + 1] + behind * step(soft[i], soft[i + CARRIERS]);
                (soft[i], soft[i + CARRIERS]) = (z.re, z.im);
            }
        }
    }

    /// Scales each carrier by how reliable it has been, so faded ones count for less.
    /// Returns the signal to noise ratio of this frame in dB.
    fn weigh(&mut self, soft: &mut [f32]) -> f32 {
        let mut average = vec![0f32; CARRIERS];
        let mut square = vec![0f32; CARRIERS];
        for half in soft.chunks_exact(CARRIERS) {
            for ((a, s), &z) in average.iter_mut().zip(&mut square).zip(half) {
                *a += z.abs();
                *s += z * z;
            }
        }
        let scale = 1.0 / (2 * (SYMBOLS - 1)) as f32;
        average
            .iter_mut()
            .chain(&mut square)
            .for_each(|v| *v *= scale);
        let signal: f32 = average.iter().map(|a| a * a).sum();
        let noise: f32 = average
            .iter()
            .zip(&square)
            .map(|(a, s)| (s - a * a).max(0.0))
            .sum();
        let fresh = self.average.is_empty();
        if fresh {
            self.average.resize(CARRIERS, 0.0);
            self.square.resize(CARRIERS, 0.0);
        }
        let mix = if fresh { 1.0 } else { 0.3 };
        for n in 0..CARRIERS {
            self.average[n] += mix * (average[n] - self.average[n]);
            self.square[n] += mix * (square[n] - self.square[n]);
        }
        let mut weight: Vec<f32> = (0..CARRIERS)
            .map(|n| self.average[n] / (self.variance(n) + 1e-6))
            .collect();
        let mut sorted = weight.clone();
        let (_, median, _) = sorted.select_nth_unstable_by(CARRIERS / 2, f32::total_cmp);
        let median = median.max(1e-9);
        weight.iter_mut().for_each(|w| *w = (*w / median).min(10.0));
        for half in soft.chunks_exact_mut(CARRIERS) {
            half.iter_mut().zip(&weight).for_each(|(z, w)| *z *= w);
        }
        // Comparing two noisy symbols doubles the noise.
        10.0 * (2.0 * signal / noise.max(1e-9)).log10()
    }

    fn variance(&self, n: usize) -> f32 {
        (self.square[n] - self.average[n] * self.average[n]).max(0.0)
    }
}

/// Phase that a whole-carrier tuning error adds from one symbol to the next.
fn shift_turn(shift: i32) -> Complex32 {
    let turns = (i64::from(shift) * SYMBOL as i64).rem_euclid(FFT as i64);
    Complex32::from_polar(1.0, -TAU * turns as f32 / FFT as f32)
}

fn normalise(soft: &mut [f32]) {
    let mean = soft.iter().map(|v| v.abs()).sum::<f32>() / soft.len() as f32;
    let scale = 1.0 / mean.max(1e-9);
    soft.iter_mut().for_each(|v| *v *= scale);
}

fn level(x: &[Complex32]) -> f32 {
    let power = x.iter().map(Complex32::norm_sqr).sum::<f32>() / x.len().max(1) as f32;
    10.0 * (power.max(1e-3) / (2.0 * 127.5 * 127.5)).log10()
}

/// Best symbol timing in `[from, from + width)`. The end of every symbol repeats at its
/// start, so the true position has the strongest correlation over all symbols.
fn sync_at(x: &[Complex32], from: usize, width: usize) -> Timing {
    let mut sums = vec![Complex64::default(); width];
    let pair = |i: usize| {
        let p = x[i] * x[i + FFT].conj();
        Complex64::new(p.re.into(), p.im.into())
    };
    for symbol in 0..SYMBOLS - 1 {
        let base = from + symbol * SYMBOL;
        let mut sum: Complex64 = (base..base + GUARD).map(pair).sum();
        for (d, total) in sums.iter_mut().enumerate() {
            *total += sum;
            sum += pair(base + d + GUARD) - pair(base + d);
        }
    }
    let (best, peak) = sums
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.norm_sqr().total_cmp(&b.1.norm_sqr()))
        .map_or((0, Default::default()), |(d, s)| (d, *s));
    let span = &x[from..from + SPAN];
    let power = span.iter().map(|v| f64::from(v.norm_sqr())).sum::<f64>() / span.len() as f64;
    let reference = (power * (GUARD * (SYMBOLS - 1)) as f64).max(1e-9);
    Timing {
        start: from + best,
        offset: (-peak.arg() / f64::from(TAU)) as f32,
        quality: (peak.norm() / reference) as f32,
    }
}

/// Finds the first frame from the silent gap between frames.
fn find_gap(x: &[Complex32]) -> Timing {
    let power: Vec<f32> = x[..2 * FRAME + NULL]
        .iter()
        .map(Complex32::norm_sqr)
        .collect();
    let mut sum: f64 = [0, FRAME]
        .iter()
        .flat_map(|&f| &power[f..f + NULL])
        .map(|&p| f64::from(p))
        .sum();
    let (mut lowest, mut at) = (sum, 0);
    for i in 0..FRAME - 1 {
        for f in [0, FRAME] {
            sum += f64::from(power[f + i + NULL]) - f64::from(power[f + i]);
        }
        if sum < lowest {
            (lowest, at) = (sum, i + 1);
        }
    }
    sync_at(x, at + NULL - SYMBOL / 2, SYMBOL)
}

/// Finds the next frame near its expected start.
fn follow(x: &[Complex32], last: &Timing) -> Timing {
    let mut now = sync_at(x, last.start.saturating_sub(TRACK), 2 * TRACK);
    now.offset += (last.offset - now.offset).round();
    now
}
