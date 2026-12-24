//! Changes the sample rate of stereo sound by cubic interpolation.

/// Interpolates between input frames. The rate can change at any time, which lets the
/// output follow the transmitter's clock.
#[derive(Default)]
pub struct Resampler {
    last: [[f32; 2]; 4],
    position: f64,
}

impl Resampler {
    /// Produces one output frame. `step` is the number of input frames per output frame,
    /// and `next` supplies input. Returns `None` when the input ran out.
    pub fn next(
        &mut self,
        step: f64,
        mut next: impl FnMut() -> Option<[f32; 2]>,
    ) -> Option<[f32; 2]> {
        while self.position >= 1.0 {
            let new = next()?;
            self.last.rotate_left(1);
            self.last[3] = new;
            self.position -= 1.0;
        }
        let t = self.position as f32;
        self.position += step;
        let [a, b, c, d] = self.last;
        Some(std::array::from_fn(|ch| {
            let (a, b, c, d) = (a[ch], b[ch], c[ch], d[ch]);
            // Catmull-Rom spline between b and c.
            b + 0.5
                * t
                * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
        }))
    }

    /// Converts a whole block of interleaved stereo.
    pub fn convert(&mut self, input: &[f32], from: u32, to: u32) -> Vec<f32> {
        if from == to {
            return input.to_vec();
        }
        let step = f64::from(from) / f64::from(to);
        let mut frames = input.chunks_exact(2).map(|f| [f[0], f[1]]);
        let mut out = Vec::with_capacity(input.len() * to as usize / from as usize + 4);
        while let Some(frame) = self.next(step, || frames.next()) {
            out.extend(frame);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_tone_clean() {
        let tone = |rate: f32, n: usize| (n as f32 * 1000.0 * std::f32::consts::TAU / rate).sin();
        let input: Vec<f32> = (0..32_000).flat_map(|n| [tone(32_000.0, n); 2]).collect();
        let mut resampler = Resampler::default();
        // In blocks, as it is used.
        let out: Vec<f32> = input
            .chunks(1920)
            .flat_map(|b| resampler.convert(b, 32_000, 48_000))
            .collect();
        assert!((out.len() as i32 / 2 - 48_000).abs() < 8);
        // The output lags by up to three input frames; compare the best alignment.
        let error = (0..100)
            .map(|shift| {
                (1000..40_000)
                    .map(|n| (out[2 * n] - tone(480_000.0, 10 * n + 10_000 * 480 - shift)).abs())
                    .fold(0.0, f32::max)
            })
            .fold(f32::MAX, f32::min);
        assert!(error < 0.03, "{error}");
    }
}
