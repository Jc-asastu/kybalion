// ============================================================================
// IV. POLARITY — The Principle of Duality
// "Everything is dual; everything has poles; everything has its pair of opposites;
//  like and unlike are the same; opposites are identical in nature, but different
//  in degree; extremes meet."
//
// Reading: opposites are the two ends of one scale, and a value sits somewhere on
// it. Two types: SpectralValue, a point on a named scale, and Qubit, whose poles
// are |0> and |1>.
//
// Laws of any polar type:
//   P1. The scale has ends:   0 <= pole_position(x) <= 1
//   P2. Zero degree:          transmute(x, 0) = x
//   P3. Degrees add up:       transmute(transmute(x, a), b) = transmute(x, a + b),
//                             as long as no pole is hit on the way. A pole is a
//                             wall: what is pushed past it is lost.
//   P4. Inversion undoes itself:  invert(invert(x)) = x
//
// Laws of the qubit (textbook quantum mechanics; a type that breaks them is not a
// qubit):
//   P5. Gates keep the norm:  |alpha|^2 + |beta|^2 = 1, before and after
//   P6. Solve et Coagula:     H H = I
//   P7. Phase is polarity seen from the side:  H X H = Z
//   P8. Global phase cannot be observed: e^(i t)|psi> gives the same
//       probabilities as |psi> whatever gate comes next.
//   P9. Relative phase can: |+> and |-> have equal odds, but after H one always
//       gives 0 and the other always gives 1.
//   P10. Measuring twice gives the same answer twice.
//
// What does not carry over: a qubit is not only "between the poles". Position is
// one number. The relative phase is a second one, and the scale does not see it.
// ============================================================================

use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::fmt;

/// A value on a scale between two poles. See the laws at the top of this file.
pub trait Polarity: fmt::Debug {
    /// Position on the scale: 0.0 is the negative pole, 1.0 the positive one.
    fn pole_position(&self) -> f64;

    /// Move along the scale. Positive degrees go to the positive pole.
    fn transmute(&self, degree: f64) -> Self;

    /// The point where the nature flips
    fn transmutation_point(&self) -> f64 {
        0.5
    }

    /// Which pole dominates?
    fn polarity_sign(&self) -> PolaritySign {
        let distance = self.pole_position() - self.transmutation_point();
        if distance.abs() < 1e-10 {
            PolaritySign::Neutral
        } else if distance > 0.0 {
            PolaritySign::Positive
        } else {
            PolaritySign::Negative
        }
    }

    /// How far from the middle: 0.0 is neutral, 1.0 is at a pole.
    fn polarization(&self) -> f64 {
        (self.pole_position() - self.transmutation_point()).abs() * 2.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PolaritySign {
    Positive,
    Negative,
    Neutral, // The transmutation point: neither and both
}

// ============================================================================
// SPECTRAL VALUE — a point on a named scale
// ============================================================================

/// "0.73 on the scale from darkness to light", where a `bool` would say "light".
#[derive(Clone, PartialEq)]
pub struct SpectralValue {
    position: f64,
    pub negative_pole: String,
    pub positive_pole: String,
    /// What is being measured. Both poles share it.
    pub nature: String,
}

impl SpectralValue {
    /// Positions outside [0, 1] are moved to the nearest pole.
    pub fn new(nature: &str, negative: &str, positive: &str, position: f64) -> Self {
        Self {
            position: position.clamp(0.0, 1.0),
            negative_pole: negative.to_string(),
            positive_pole: positive.to_string(),
            nature: nature.to_string(),
        }
    }

    /// Exactly at the transmutation point
    pub fn neutral(nature: &str, negative: &str, positive: &str) -> Self {
        Self::new(nature, negative, positive, 0.5)
    }

    pub fn full_positive(nature: &str, negative: &str, positive: &str) -> Self {
        Self::new(nature, negative, positive, 1.0)
    }

    pub fn full_negative(nature: &str, negative: &str, positive: &str) -> Self {
        Self::new(nature, negative, positive, 0.0)
    }
}

impl Polarity for SpectralValue {
    fn pole_position(&self) -> f64 {
        self.position
    }

    fn transmute(&self, degree: f64) -> Self {
        Self {
            position: (self.position + degree).clamp(0.0, 1.0),
            ..self.clone()
        }
    }
}

impl fmt::Debug for SpectralValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}[{:.2}] ({} ←→ {})",
            self.nature, self.position, self.negative_pole, self.positive_pole
        )
    }
}

impl fmt::Display for SpectralValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self.polarity_sign() {
            PolaritySign::Positive => &self.positive_pole,
            PolaritySign::Negative => &self.negative_pole,
            PolaritySign::Neutral => "balanced",
        };
        write!(f, "{}: {:.0}% {label}", self.nature, self.polarization() * 100.0)
    }
}

// ============================================================================
// QUBIT
// ============================================================================

/// A complex number: (real, imaginary).
pub type Complex = (f64, f64);

fn add(a: Complex, b: Complex) -> Complex {
    (a.0 + b.0, a.1 + b.1)
}

fn mul(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn norm_squared(a: Complex) -> f64 {
    a.0 * a.0 + a.1 * a.1
}

fn turn(angle: f64) -> Complex {
    (angle.cos(), angle.sin())
}

/// A 2x2 matrix acting on the amplitudes, by rows.
pub type Gate = [[Complex; 2]; 2];

/// Hadamard: takes a pole to the middle and back.
pub const H: Gate = [
    [(FRAC_1_SQRT_2, 0.0), (FRAC_1_SQRT_2, 0.0)],
    [(FRAC_1_SQRT_2, 0.0), (-FRAC_1_SQRT_2, 0.0)],
];
/// Exchanges the poles.
pub const X: Gate = [[(0.0, 0.0), (1.0, 0.0)], [(1.0, 0.0), (0.0, 0.0)]];
/// Flips the relative phase.
pub const Z: Gate = [[(1.0, 0.0), (0.0, 0.0)], [(0.0, 0.0), (-1.0, 0.0)]];
/// A quarter turn of the relative phase.
pub const S: Gate = [[(1.0, 0.0), (0.0, 0.0)], [(0.0, 0.0), (0.0, 1.0)]];

/// A qubit, `alpha|0> + beta|1>`, with complex amplitudes.
///
/// The fields are private so that every value has norm 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Qubit {
    alpha: Complex,
    beta: Complex,
}

impl Qubit {
    /// Scale two amplitudes to norm 1. `None` if they are zero or not finite.
    pub fn new(alpha: Complex, beta: Complex) -> Option<Self> {
        let norm = (norm_squared(alpha) + norm_squared(beta)).sqrt();
        (norm.is_finite() && norm > 0.0).then_some(Self {
            alpha: (alpha.0 / norm, alpha.1 / norm),
            beta: (beta.0 / norm, beta.1 / norm),
        })
    }

    /// |0>, the negative pole
    pub fn zero() -> Self {
        Self {
            alpha: (1.0, 0.0),
            beta: (0.0, 0.0),
        }
    }

    /// |1>, the positive pole
    pub fn one() -> Self {
        Self::zero().apply(X)
    }

    /// |+>, halfway, with relative phase 0
    pub fn plus() -> Self {
        Self::zero().apply(H)
    }

    /// |->, halfway, with relative phase pi
    pub fn minus() -> Self {
        Self::one().apply(H)
    }

    /// From the angles of the Bloch sphere: `theta` in [0, pi] down from |0>, and
    /// `phi` around the axis.
    pub fn from_bloch(theta: f64, phi: f64) -> Self {
        let half = theta.clamp(0.0, PI) / 2.0;
        Self {
            alpha: (half.cos(), 0.0),
            beta: mul((half.sin(), 0.0), turn(phi)),
        }
    }

    pub fn amplitudes(&self) -> (Complex, Complex) {
        (self.alpha, self.beta)
    }

    /// Point on the Bloch sphere. |0> is (0, 0, 1) and |+> is (1, 0, 0).
    pub fn bloch(&self) -> (f64, f64, f64) {
        let (a, b) = (self.alpha, self.beta);
        let overlap = mul((a.0, -a.1), b);
        (
            2.0 * overlap.0,
            2.0 * overlap.1,
            norm_squared(a) - norm_squared(b),
        )
    }

    /// Phase of |1> relative to |0>, in (-pi, pi]. Meaningless at the poles.
    pub fn relative_phase(&self) -> f64 {
        let (x, y, _) = self.bloch();
        y.atan2(x)
    }

    pub fn prob_zero(&self) -> f64 {
        norm_squared(self.alpha)
    }

    pub fn prob_one(&self) -> f64 {
        norm_squared(self.beta)
    }

    /// Apply a gate. The matrix must be unitary; that is what keeps law P5.
    pub fn apply(&self, gate: Gate) -> Self {
        let row = |r: [Complex; 2]| add(mul(r[0], self.alpha), mul(r[1], self.beta));
        Self {
            alpha: row(gate[0]),
            beta: row(gate[1]),
        }
    }

    /// The Hadamard gate. On the Bloch sphere it sends (x, y, z) to (z, -y, x):
    /// half a turn around the axis between x and z.
    pub fn hadamard(&self) -> Self {
        self.apply(H)
    }

    /// Turn the phase of |1> only. The odds stay, the state changes.
    pub fn phase_shift(&self, angle: f64) -> Self {
        self.apply([[(1.0, 0.0), (0.0, 0.0)], [(0.0, 0.0), turn(angle)]])
    }

    /// Turn both phases together. No experiment can tell the difference.
    pub fn global_phase(&self, angle: f64) -> Self {
        self.apply([[turn(angle), (0.0, 0.0)], [(0.0, 0.0), turn(angle)]])
    }

    /// Measure in the |0>, |1> basis.
    ///
    /// The randomness comes from outside: with `threshold` uniform in [0, 1) the
    /// outcomes follow the Born rule. Fix it to repeat a run.
    pub fn measure(&self, threshold: f64) -> MeasurementResult {
        let p1 = self.prob_one();
        let value = threshold < p1;
        let probability = if value { p1 } else { 1.0 - p1 };
        MeasurementResult {
            collapsed: if value { Self::one() } else { Self::zero() },
            value,
            probability,
            potential_lost: 1.0 - probability,
        }
    }
}

/// Position is theta/pi on the Bloch sphere.
///
/// `transmute` slides along a meridian and stops at the poles. It is not a quantum
/// gate: a rotation would go through the pole and come back on the other side.
/// Neither is [`invert`], which reflects the sphere. The gate that exchanges the
/// poles is [`X`], and it also turns the phase around.
impl Polarity for Qubit {
    fn pole_position(&self) -> f64 {
        let (x, y, z) = self.bloch();
        x.hypot(y).atan2(z) / PI
    }

    fn transmute(&self, degree: f64) -> Self {
        Self::from_bloch((self.pole_position() + degree) * PI, self.relative_phase())
    }
}

/// Amplitudes, with the global phase taken out so that alpha is real.
impl fmt::Display for Qubit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (re, im) = mul((self.prob_one().sqrt(), 0.0), turn(self.relative_phase()));
        write!(
            f,
            "{:.2}|0⟩ + ({re:.2}{im:+.2}i)|1⟩  (P(0)={:.1}%, P(1)={:.1}%)",
            self.prob_zero().sqrt(),
            self.prob_zero() * 100.0,
            self.prob_one() * 100.0
        )
    }
}

/// The result of a measurement
#[derive(Debug)]
pub struct MeasurementResult {
    /// The state afterwards, at a pole
    pub collapsed: Qubit,
    /// true = |1>, false = |0>
    pub value: bool,
    /// The probability this outcome had
    pub probability: f64,
    /// The probability of the path not taken
    pub potential_lost: f64,
}

impl fmt::Display for MeasurementResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Measured: |{}⟩ (p={:.1}%, potential lost: {:.1}%)",
            u8::from(self.value),
            self.probability * 100.0,
            self.potential_lost * 100.0
        )
    }
}

// ============================================================================
// POLAR OPERATIONS
// ============================================================================

/// The point halfway between two values.
pub fn reconcile<P: Polarity>(a: &P, b: &P) -> f64 {
    (a.pole_position() + b.pole_position()) / 2.0
}

/// Split a value into two, the same distance to each side.
pub fn polarize(neutral: &SpectralValue, degree: f64) -> (SpectralValue, SpectralValue) {
    let degree = degree.clamp(0.0, 0.5);
    (neutral.transmute(degree), neutral.transmute(-degree))
}

/// Move to the mirror position on the scale.
pub fn invert<P: Polarity>(value: &P) -> P {
    value.transmute(1.0 - 2.0 * value.pole_position())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spectrum_between_poles() {
        let warm = SpectralValue::new("Temperature", "Cold", "Hot", 0.75);
        assert_eq!(warm.polarity_sign(), PolaritySign::Positive);
        assert!((warm.polarization() - 0.5).abs() < 1e-10);
        let cold = SpectralValue::full_negative("Temperature", "Cold", "Hot");
        assert_eq!(cold.polarity_sign(), PolaritySign::Negative);
        assert_eq!(cold.transmute(0.7).polarity_sign(), PolaritySign::Positive);
    }

    #[test]
    fn polarize_and_reconcile() {
        let unity = SpectralValue::neutral("Force", "Yin", "Yang");
        let (yang, yin) = polarize(&unity, 0.5);
        assert_eq!(yang.pole_position(), 1.0);
        assert_eq!(yin.pole_position(), 0.0);
        assert_eq!(reconcile(&yang, &yin), 0.5);
    }

    #[test]
    fn named_states() {
        for (q, position, zero) in [
            (Qubit::zero(), 0.0, 1.0),
            (Qubit::one(), 1.0, 0.0),
            (Qubit::plus(), 0.5, 0.5),
            (Qubit::minus(), 0.5, 0.5),
        ] {
            assert!((q.pole_position() - position).abs() < 1e-12);
            assert!((q.prob_zero() - zero).abs() < 1e-12);
        }
    }

    #[test]
    fn hadamard_leaves_its_own_axis_alone() {
        // The state 45 degrees between |0> and |+> is an eigenvector of H.
        let axis = Qubit::from_bloch(PI / 4.0, 0.0);
        assert!((axis.hadamard().prob_zero() - axis.prob_zero()).abs() < 1e-12);
    }

    #[test]
    fn plus_and_minus_print_differently() {
        assert_ne!(Qubit::plus().to_string(), Qubit::minus().to_string());
    }

    #[test]
    fn impossible_amplitudes_are_refused() {
        assert_eq!(Qubit::new((0.0, 0.0), (0.0, 0.0)), None);
        assert_eq!(Qubit::new((f64::NAN, 0.0), (1.0, 0.0)), None);
    }
}
