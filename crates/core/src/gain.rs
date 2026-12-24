//! Finds the tuner gain with the best reception by trying it out.
//!
//! The right gain depends on the stick, the antenna and the channel. Input level alone
//! is a poor guide, because some tuners adjust themselves. The signal to noise ratio
//! tells directly.

/// Frames to ignore after a change, while old samples are still on their way.
const SETTLE: usize = 3;
/// Frames to average per setting.
const MEASURE: usize = 4;

pub struct Search {
    gains: Vec<i32>,
    /// Settings still to try, as positions in `gains`.
    queue: Vec<usize>,
    results: Vec<(usize, f32)>,
    current: usize,
    /// The new gain has reached the samples.
    applied: bool,
    seen: usize,
    sum: f32,
    refined: bool,
}

pub enum Step {
    Wait,
    Try(i32),
    /// The search is over; use this gain.
    Done(i32),
}

/// A sensible gain for a channel nothing is known about.
pub fn starting_point(gains: &[i32]) -> Option<i32> {
    gains.get(gains.len() * 2 / 3).copied()
}

impl Search {
    /// Starts a search, and returns the first gain to try.
    pub fn new(gains: &[i32]) -> Option<(Self, i32)> {
        if gains.len() < 2 {
            return None;
        }
        // Try everything on simple tuners, and an even selection on others.
        let count = gains.len().min(6);
        let mut queue: Vec<usize> = (0..count)
            .map(|i| i * (gains.len() - 1) / (count - 1))
            .rev()
            .collect();
        let current = queue.pop()?;
        let first = gains[current];
        let search = Self {
            refined: count == gains.len(),
            gains: gains.to_vec(),
            queue,
            results: Vec::new(),
            current,
            applied: false,
            seen: 0,
            sum: 0.0,
        };
        Some((search, first))
    }

    pub fn applied(&mut self, gain: i32) {
        self.applied |= gain == self.gains[self.current];
    }

    /// Takes the quality of the next frame, or `None` if there was no signal.
    pub fn frame(&mut self, snr: Option<f32>) -> Step {
        if !self.applied {
            return Step::Wait;
        }
        self.seen += 1;
        if self.seen <= SETTLE {
            return Step::Wait;
        }
        self.sum += snr.unwrap_or(-10.0);
        if self.seen < SETTLE + MEASURE {
            return Step::Wait;
        }
        self.results.push((self.current, self.sum / MEASURE as f32));
        self.applied = false;
        self.seen = 0;
        self.sum = 0.0;
        if self.queue.is_empty() && !self.refined {
            self.refined = true;
            let (best, _) = self.best();
            let near = self.gains.len() / 12 + 1;
            self.queue = [best.saturating_sub(near), best + near]
                .into_iter()
                .filter(|&i| i < self.gains.len() && self.results.iter().all(|r| r.0 != i))
                .collect();
        }
        match self.queue.pop() {
            Some(next) => {
                self.current = next;
                Step::Try(self.gains[next])
            }
            None => Step::Done(self.gains[self.best().0]),
        }
    }

    fn best(&self) -> (usize, f32) {
        self.results
            .iter()
            .copied()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((0, 0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(gains: &[i32], quality: impl Fn(i32) -> Option<f32>) -> (i32, usize) {
        let (mut search, mut gain) = Search::new(gains).unwrap();
        for frames in 1.. {
            search.applied(gain);
            match search.frame(quality(gain)) {
                Step::Wait => {}
                Step::Try(next) => gain = next,
                Step::Done(best) => return (best, frames),
            }
        }
        unreachable!()
    }

    #[test]
    fn finds_the_measured_optimum() {
        // Measured on an FC0012 stick on channel 10A.
        let measured = |g| {
            Some(match g {
                -99 => 10.1,
                -40 => 9.1,
                71 => 13.2,
                179 => 13.7,
                _ => 11.4,
            })
        };
        assert_eq!(run(&[-99, -40, 71, 179, 192], measured), (179, 35));
    }

    #[test]
    fn narrows_down_fine_steps() {
        let gains: Vec<i32> = (0..29).map(|i| i * 17).collect();
        let (best, frames) = run(&gains, |g| {
            (g > 60).then(|| 15.0 - (g - 330).abs() as f32 / 40.0)
        });
        assert!((best - 330).abs() <= 45, "{best}");
        assert!(frames <= 60);
    }
}
