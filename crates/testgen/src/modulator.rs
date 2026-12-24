//! OFDM modulation, plus the imperfections of a cheap receiver.

use daboxide_dab::tables::{CARRIER_ORDER, CARRIERS, FFT, GUARD, NULL, SYMBOL_BITS};
use rustfft::{Fft, FftPlanner, num_complex::Complex32};
use std::f32::consts::{FRAC_1_SQRT_2, TAU};
use std::sync::Arc;

pub struct Modulator {
    fft: Arc<dyn Fft<f32>>,
    noise: f32,
    /// Phase change per sample caused by the tuning error.
    step: f32,
    phase: f32,
    random: u64,
}

/// Average amplitude of the signal in units of the 8-bit samples.
const LEVEL: f32 = 28.0;

impl Modulator {
    pub fn new(snr: f32, offset: f32) -> Self {
        Self {
            fft: FftPlanner::new().plan_fft_inverse(FFT),
            // Noise fills the whole bandwidth, the signal only the carriers in use.
            noise: LEVEL * 10f32.powf(-snr / 20.0) * (FFT as f32 / CARRIERS as f32).sqrt(),
            step: TAU * offset / 2_048_000.0,
            phase: 0.0,
            random: 0x9E37_79B9_7F4A_7C15,
        }
    }

    fn uniform(&mut self) -> f32 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        ((self.random >> 40) as f32 + 1.0) / 16_777_217.0
    }

    fn gauss(&mut self) -> Complex32 {
        let (a, b) = (self.uniform(), self.uniform());
        Complex32::from_polar((-a.ln()).sqrt(), TAU * b)
    }

    /// Modulates the bits of the 75 data symbols into one transmission frame.
    pub fn frame(&mut self, bits: &[u8]) -> Vec<u8> {
        let mut x = vec![Complex32::default(); NULL];
        // The receiver does not rely on the contents of the reference symbol, so any
        // fixed phases will do here.
        let mut carriers: Vec<Complex32> = (0..CARRIERS)
            .map(|n| Complex32::from_polar(1.0, TAU * (n * n % 97) as f32 / 97.0))
            .collect();
        self.symbol(&carriers, &mut x);
        for data in bits.chunks_exact(SYMBOL_BITS) {
            let (re, im) = data.split_at(CARRIERS);
            for (n, c) in carriers.iter_mut().enumerate() {
                let part = |b: u8| {
                    if b == 0 {
                        FRAC_1_SQRT_2
                    } else {
                        -FRAC_1_SQRT_2
                    }
                };
                *c *= Complex32::new(part(re[n]), part(im[n]));
            }
            self.symbol(&carriers, &mut x);
        }
        let mut out = Vec::with_capacity(x.len() * 2);
        for v in x {
            let v = v * Complex32::from_polar(1.0, self.phase) + self.gauss() * self.noise;
            self.phase = (self.phase + self.step) % TAU;
            out.extend([v.re, v.im].map(|p| (p + 127.5).round().clamp(0.0, 255.0) as u8));
        }
        out
    }

    fn symbol(&self, carriers: &[Complex32], out: &mut Vec<Complex32>) {
        let mut bins = vec![Complex32::default(); FFT];
        for (&k, &c) in CARRIER_ORDER.iter().zip(carriers) {
            bins[k.rem_euclid(FFT as i32) as usize] = c * LEVEL / (CARRIERS as f32).sqrt();
        }
        self.fft.process(&mut bins);
        out.extend_from_slice(&bins[FFT - GUARD..]);
        out.extend_from_slice(&bins);
    }
}
