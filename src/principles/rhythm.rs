// ============================================================================
// V. RHYTHM — The Principle of Cycles
// "Everything flows, out and in; everything has its tides; all things rise and
//  fall; the pendulum-swing manifests in everything; the measure of the swing to
//  the right is the measure of the swing to the left; rhythm compensates."
//
// Reading: something that comes back to where it was after a fixed number of
// steps, and the problem of finding that number.
//
// Laws:
//   R1. Return:          after period() ticks the state is exactly the same
//   R2. Equal swings:    half a period later the value is the opposite one
//   R3. Compensation:    value + amplitude * compensate() = 0 for a free pendulum
//   R4. Hidden period:   detect_period finds the least period of a sequence that
//                        repeats at least twice
//
// R1 to R3 are facts about the sine function, so they mostly test the plumbing.
// The plumbing did fail: an earlier `tick()` returned the amplitude, not the state.
// R4 is the law with content.
//
// Metaphors, with no law behind them:
//   - Neutralizing the pendulum as constant-time code. Both remove a variation that
//     somebody could observe. Nothing here measures or guarantees execution time.
//   - Period finding as Shor's algorithm. Shor's quantum step also finds a period,
//     but of a function whose period is far too long to list. `detect_period` needs
//     the whole sequence in memory and takes quadratic time.
// ============================================================================

use std::f64::consts::PI;
use std::fmt;

/// How far apart two phases are on the circle, from 0.0 to 0.5.
fn phase_distance(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(1.0);
    d.min(1.0 - d)
}

/// A process that goes in cycles. See the laws at the top of this file.
pub trait Rhythm: fmt::Debug {
    type State;

    /// Advance one step and return the new state.
    fn tick(&mut self) -> Self::State;

    /// Position in the cycle, in [0, 1)
    fn phase(&self) -> f64;

    /// Ticks in a full cycle
    fn period(&self) -> u64;

    /// Ticks so far
    fn current_tick(&self) -> u64;

    /// The Law of Neutralization: the push that cancels a swing of amplitude 1.
    fn compensate(&self) -> f64 {
        -((2.0 * PI * self.phase()).sin())
    }

    /// Is the swing at its widest?
    fn at_peak(&self) -> bool {
        phase_distance(self.phase(), 0.25) < 0.01 || phase_distance(self.phase(), 0.75) < 0.01
    }

    /// Is the swing passing through the middle?
    fn at_crossing(&self) -> bool {
        phase_distance(self.phase(), 0.0) < 0.01 || phase_distance(self.phase(), 0.5) < 0.01
    }
}

// ============================================================================
// PENDULUM
// ============================================================================

/// Swings between -amplitude and +amplitude. It can be dampened to stillness.
#[derive(Clone)]
pub struct Pendulum {
    pub amplitude: f64,
    period_ticks: u64,
    tick: u64,
    dampening: f64, // 0.0 = free swing, 1.0 = fully neutralized
}

impl Pendulum {
    /// # Panics
    /// If `period` is zero.
    pub fn new(amplitude: f64, period: u64) -> Self {
        assert!(period > 0, "a cycle needs at least one tick");
        Self {
            amplitude,
            period_ticks: period,
            tick: 0,
            dampening: 0.0,
        }
    }

    /// Reduce the swing. 1.0 stops it.
    pub fn dampen(&mut self, amount: f64) {
        self.dampening = (self.dampening + amount).clamp(0.0, 1.0);
    }

    /// Current position of the swing
    pub fn value(&self) -> f64 {
        self.amplitude * (1.0 - self.dampening) * (2.0 * PI * self.phase()).sin()
    }

    /// Back to the start of the cycle
    pub fn reset(&mut self) {
        self.tick = 0;
    }
}

impl fmt::Debug for Pendulum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Pendulum(amp={:.2}, period={}, tick={}, dampening={:.2}, value={:.4})",
            self.amplitude,
            self.period_ticks,
            self.tick,
            self.dampening,
            self.value()
        )
    }
}

impl Rhythm for Pendulum {
    type State = f64;

    fn tick(&mut self) -> f64 {
        self.tick += 1;
        self.value()
    }

    fn phase(&self) -> f64 {
        (self.tick % self.period_ticks) as f64 / self.period_ticks as f64
    }

    fn period(&self) -> u64 {
        self.period_ticks
    }

    fn current_tick(&self) -> u64 {
        self.tick
    }
}

// ============================================================================
// PERIOD DETECTION
// ============================================================================

/// Find the period of a sequence: the shift that makes it most like itself.
///
/// For each shift, take the mean squared difference between the sequence and its
/// shifted copy, and divide by what unrelated values would give (twice the
/// variance). 0 is a perfect repeat, 1 is no relation. The first perfect repeat
/// wins, so multiples of the period are never returned for exact data. `None` for
/// constant sequences and when nothing repeats well.
pub fn detect_period(values: &[f64]) -> Option<PeriodDetection> {
    let n = values.len();
    if values.iter().all(|v| *v == values[0]) {
        return None;
    }
    let mean = values.iter().sum::<f64>() / n as f64;
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n as f64;

    let mut best = (0, 1.0);
    for lag in 1..=n / 2 {
        let shifted = values.iter().zip(&values[lag..]);
        let difference = shifted.map(|(a, b)| (a - b).powi(2)).sum::<f64>();
        let relative = difference / ((n - lag) as f64 * 2.0 * variance);
        if relative < best.1 {
            best = (lag, relative);
        }
        if relative < 1e-12 {
            break; // a perfect repeat, up to rounding
        }
    }

    let (period, difference) = best;
    (difference < 0.7).then_some(PeriodDetection {
        period,
        confidence: 1.0 - difference,
        frequency: 1.0 / period as f64,
    })
}

#[derive(Debug)]
pub struct PeriodDetection {
    pub period: usize,
    /// 1.0 for a perfect repeat
    pub confidence: f64,
    pub frequency: f64,
}

impl fmt::Display for PeriodDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Period: {} ticks (freq: {:.4}, confidence: {:.2}%)",
            self.period,
            self.frequency,
            self.confidence * 100.0
        )
    }
}

// ============================================================================
// TWO RHYTHMS
// ============================================================================

/// Are two rhythms at the same point of their cycles?
pub fn synchronized<R1: Rhythm, R2: Rhythm>(a: &R1, b: &R2) -> bool {
    phase_distance(a.phase(), b.phase()) < 0.05
}

/// Do two rhythms have the same period, whatever their phase?
pub fn entrained<R1: Rhythm, R2: Rhythm>(a: &R1, b: &R2) -> bool {
    a.period() == b.period()
}

/// How two rhythms add up: +1 in phase, -1 in opposition.
pub fn interference(phase_a: f64, phase_b: f64) -> f64 {
    (2.0 * PI * phase_distance(phase_a, phase_b)).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_returns_the_state() {
        let mut p = Pendulum::new(3.0, 8);
        let swing: Vec<f64> = (0..8).map(|_| p.tick()).collect();
        let s = 3.0 / 2f64.sqrt();
        for (found, expected) in swing.iter().zip([s, 3.0, s, 0.0, -s, -3.0, -s, 0.0]) {
            assert!((found - expected).abs() < 1e-12);
        }
    }

    #[test]
    fn dampening_reduces_swing() {
        let mut p = Pendulum::new(1.0, 4);
        p.dampen(0.5);
        assert!((p.tick() - 0.5).abs() < 1e-12);
        p.dampen(0.5);
        assert_eq!(p.value(), 0.0);
    }

    #[test]
    fn detect_periodic_signal() {
        // A sampled sine repeats only up to rounding.
        let wave = |i| (2.0 * PI * i as f64 / 10.0).sin();
        let clean: Vec<f64> = (0..200).map(wave).collect();
        assert_eq!(detect_period(&clean).unwrap().period, 10);
        // Constants and very short data have no period.
        assert!(detect_period(&[42.0; 100]).is_none());
        assert!(detect_period(&[]).is_none());
        assert!(detect_period(&[1.0]).is_none());
    }

    #[test]
    fn phases_wrap_around() {
        let mut a = Pendulum::new(1.0, 200);
        let b = Pendulum::new(2.0, 200);
        assert!(synchronized(&a, &b) && entrained(&a, &b));
        for _ in 0..199 {
            a.tick();
        }
        // Phases 0.995 and 0 are neighbours on the circle.
        assert!(synchronized(&a, &b) && a.at_crossing());
        assert!((interference(0.0, 0.0) - 1.0).abs() < 1e-12);
        assert!((interference(0.9, 0.4) + 1.0).abs() < 1e-12);
    }

    #[test]
    #[should_panic(expected = "at least one tick")]
    fn a_cycle_of_nothing_is_refused() {
        Pendulum::new(1.0, 0);
    }
}
