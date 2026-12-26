// ============================================================================
// III. VIBRATION — The Principle of Frequency
// "Nothing rests; everything moves; everything vibrates."
//
// Reading: a sequence can be described by its values or by its frequencies. The
// Fourier transform moves between the two descriptions.
//
// Two transforms, for two purposes:
//
//   ntt / intt   Exact. Integers modulo the prime 2^64 - 2^32 + 1, where 7 plays
//                the role of e^(2*pi*i). No rounding, so the laws are equalities.
//   Spectrum     The discrete Fourier transform in f64. Approximate, but its
//                frequencies, amplitudes and phases can be read and plotted.
//
// Laws of the exact transform (a, b sequences of the same length n):
//   V1. There and back:   intt(ntt(a)) = a
//   V2. Linear:           ntt(x*a + y*b) = x*ntt(a) + y*ntt(b)
//   V3. Convolution:      ntt(a (*) b) = ntt(a) . ntt(b)
//       Mixing every value with every other, below, is one product per frequency,
//       above. V3 is a homomorphism in the sense of Correspondence.
//
// Laws of the analytic view, for bytes:
//   V4. There and back:   Spectrum::from_bytes(d).to_bytes(d.len()) = d
//   V5. Mirror:           bin n-k is the conjugate of bin k, so for real data the
//                         bins 0..=n/2 are enough to rebuild everything.
//
// Resonance, harmony and attunement below are metaphors: small formulas with
// musical names. `resonates_with` is a very loose test. About 73% of all
// frequency ratios between 1 and 2 pass it (see `resonance_is_a_loose_test`).
// ============================================================================

use std::f64::consts::PI;
use std::fmt::Debug;

/// Every piece of information vibrates at a frequency.
/// The frequency determines how it manifests and what it resonates with.
pub trait Vibration: Debug {
    /// The fundamental frequency of this information
    fn frequency(&self) -> f64;

    /// The harmonic overtones — secondary frequencies that color the vibration
    fn harmonics(&self) -> Vec<f64> {
        let f = self.frequency();
        (2..=7).map(|n| f * n as f64).collect()
    }

    /// The amplitude — intensity of manifestation at this frequency
    fn amplitude(&self) -> f64 {
        1.0 // default: unit amplitude
    }

    /// The phase — where in the cycle this vibration currently is [0, 2π)
    fn phase(&self) -> f64 {
        0.0 // default: zero phase
    }

    /// Sample this vibration at a point in time
    fn sample(&self, t: f64) -> f64 {
        self.amplitude() * (2.0 * PI * self.frequency() * t + self.phase()).sin()
    }

    /// Is the ratio of the two frequencies close to p/q with q <= 8?
    /// Octave = 2:1, fifth = 3:2, fourth = 4:3. A metaphor with a loose tolerance:
    /// most ratios pass.
    fn resonates_with<V: Vibration>(&self, other: &V) -> bool {
        let f1 = self.frequency();
        let f2 = other.frequency();
        if f1 == 0.0 || f2 == 0.0 {
            return false;
        }
        let ratio = if f1 > f2 { f1 / f2 } else { f2 / f1 };

        // Ratios from 1:1 up to 8:1 (three octaves)
        for q in 1..=8u32 {
            for p in q..=(q * 8) {
                let target = p as f64 / q as f64;
                if (ratio - target).abs() < 0.02 {
                    return true;
                }
            }
        }
        false
    }
}

// ============================================================================
// WAVEFORM — A concrete vibrating entity
// ============================================================================

/// A Waveform is the fundamental vibrating object.
/// It represents information expressed as oscillation.
#[derive(Debug, Clone)]
pub struct Waveform {
    pub freq: f64,
    pub amp: f64,
    pub phi: f64, // phase
}

impl Waveform {
    pub fn new(freq: f64, amp: f64, phi: f64) -> Self {
        Self { freq, amp, phi }
    }

    /// Pure tone at a given frequency
    pub fn pure(freq: f64) -> Self {
        Self::new(freq, 1.0, 0.0)
    }

    /// The "vibration" of silence — zero frequency, pure potential
    pub fn stillness() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
}

impl Vibration for Waveform {
    fn frequency(&self) -> f64 {
        self.freq
    }
    fn amplitude(&self) -> f64 {
        self.amp
    }
    fn phase(&self) -> f64 {
        self.phi
    }
}

// ============================================================================
// THE EXACT TRANSFORM — number-theoretic transform
// ============================================================================

/// The prime 2^64 - 2^32 + 1.
pub const PRIME: u64 = 0xffff_ffff_0000_0001;

/// Every nonzero residue is a power of 7.
const GENERATOR: u64 = 7;

pub(crate) fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    (a as u128 * b as u128 % m as u128) as u64
}

pub(crate) fn pow_mod(mut base: u64, mut exponent: u64, m: u64) -> u64 {
    let mut result = 1 % m;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = mul_mod(result, base, m);
        }
        base = mul_mod(base, base, m);
        exponent >>= 1;
    }
    result
}

/// Evaluate the polynomial with these coefficients at every power of `root`.
// ponytail: O(n^2), straight from the definition. Use butterflies if n grows past a few thousand.
fn evaluate(values: &[u64], root: u64) -> Vec<u64> {
    (0..values.len() as u64)
        .map(|k| {
            let x = pow_mod(root, k, PRIME);
            values.iter().rev().fold(0, |sum, &v| {
                ((mul_mod(sum, x, PRIME) as u128 + v as u128) % PRIME as u128) as u64
            })
        })
        .collect()
}

/// An n-th root of unity, if there is one: n must divide PRIME - 1, which is
/// 2^32 * 3 * 5 * 17 * 257 * 65537.
fn root_of_unity(n: usize) -> Option<u64> {
    let n = n as u64;
    (PRIME - 1)
        .is_multiple_of(n)
        .then(|| pow_mod(GENERATOR, (PRIME - 1) / n, PRIME))
}

/// The exact spectrum of a sequence. Values are read modulo [`PRIME`].
/// `None` if the length does not divide PRIME - 1. Every power of two up to 2^32
/// does.
pub fn ntt(values: &[u64]) -> Option<Vec<u64>> {
    Some(evaluate(values, root_of_unity(values.len())?))
}

/// The sequence with this exact spectrum.
pub fn intt(spectrum: &[u64]) -> Option<Vec<u64>> {
    let n = spectrum.len() as u64;
    let inverse = |x| pow_mod(x, PRIME - 2, PRIME);
    let unscaled = evaluate(spectrum, inverse(root_of_unity(spectrum.len())?));
    Some(unscaled.iter().map(|&v| mul_mod(v, inverse(n), PRIME)).collect())
}

// ============================================================================
// SPECTRUM — The frequency decomposition of any data
// ============================================================================

/// The discrete Fourier transform of a byte sequence: one waveform per bin.
/// Computed in f64, so this is for looking, not for hashing.
#[derive(Debug, Clone)]
pub struct Spectrum {
    /// Frequency components: (frequency, amplitude, phase)
    pub components: Vec<Waveform>,
}

impl Spectrum {
    /// Decompose bytes into frequencies.
    pub fn from_bytes(data: &[u8]) -> Self {
        let n = data.len();
        if n == 0 {
            return Self { components: vec![] };
        }

        let mut components = Vec::new();
        let samples: Vec<f64> = data.iter().map(|&b| b as f64).collect();

        // All n bins. Bins past n/2 mirror the first half (law V5).
        for k in 0..n {
            let mut real = 0.0;
            let mut imag = 0.0;

            for (i, sample) in samples.iter().enumerate() {
                let angle = 2.0 * PI * k as f64 * i as f64 / n as f64;
                real += sample * angle.cos();
                imag -= sample * angle.sin();
            }

            let amplitude = (real * real + imag * imag).sqrt() / n as f64;
            let phase = imag.atan2(real);
            let frequency = k as f64 / n as f64;

            // Drop bins that are zero up to rounding
            if amplitude > 1e-10 {
                components.push(Waveform::new(frequency, amplitude, phase));
            }
        }

        Self { components }
    }

    /// Rebuild the bytes. `length` must be the length of the original data.
    pub fn to_bytes(&self, length: usize) -> Vec<u8> {
        let mut samples = vec![0.0_f64; length];
        let n = length as f64;

        for component in &self.components {
            let k = (component.freq * n).round() as usize;
            // Recover the original DFT coefficients from amplitude and phase
            // phase = atan2(imag, real) where imag was negated in forward DFT
            let real = component.amp * component.phi.cos() * n;
            let imag = component.amp * component.phi.sin() * n;
            for (i, sample) in samples.iter_mut().enumerate() {
                let angle = 2.0 * PI * k as f64 * i as f64 / n;
                // IDFT with conjugate: x[n] = (1/N) Σ (real*cos - imag*sin)
                *sample += (real * angle.cos() - imag * angle.sin()) / n;
            }
        }

        samples
            .iter()
            .map(|&s| s.round().clamp(0.0, 255.0) as u8)
            .collect()
    }

    /// The strongest bin, leaving out the constant part
    pub fn dominant(&self) -> Option<&Waveform> {
        self.components
            .iter()
            .filter(|w| w.freq > 0.0) // exclude DC component
            .max_by(|a, b| a.amp.partial_cmp(&b.amp).unwrap())
    }

    /// Root of the summed squared amplitudes
    pub fn energy(&self) -> f64 {
        self.components.iter().map(|w| w.amp * w.amp).sum::<f64>().sqrt()
    }

    /// Number of bins with amplitude above 0.01
    pub fn complexity(&self) -> usize {
        self.components.iter().filter(|w| w.amp > 0.01).count()
    }
}

// ============================================================================
// HARMONIC OPERATIONS — manipulate vibration directly
// ============================================================================

/// Combine two waveforms. A metaphor, not acoustics: two real tones add up only
/// when their frequencies and phases match.
pub fn harmonize(a: &Waveform, b: &Waveform) -> HarmonicResult {
    if a.resonates_with(b) {
        let combined_amp = a.amp + b.amp;
        let avg_phase = (a.phi + b.phi) / 2.0;
        HarmonicResult::Harmony(Waveform::new(a.freq, combined_amp, avg_phase))
    } else {
        let beat_freq = (a.freq - b.freq).abs();
        HarmonicResult::Dissonance {
            beat_frequency: beat_freq,
            tension: 1.0 - (a.freq / b.freq - (a.freq / b.freq).round()).abs().min(1.0),
        }
    }
}

/// Attune a waveform: move its frequency toward a target.
pub fn attune(wave: &Waveform, target_freq: f64, degree: f64) -> Waveform {
    let degree = degree.clamp(0.0, 1.0);
    let new_freq = wave.freq + (target_freq - wave.freq) * degree;
    Waveform::new(new_freq, wave.amp, wave.phi)
}

#[derive(Debug)]
pub enum HarmonicResult {
    /// Frequencies are harmonically related — they amplify
    Harmony(Waveform),
    /// Frequencies clash — produces a beat frequency (audible as roughness)
    Dissonance {
        beat_frequency: f64,
        tension: f64, // 1.0 when the ratio is a whole number, 0.5 when it is halfway
    },
}

// ============================================================================
// VIBRATION for primitive types — everything vibrates
// ============================================================================

/// A byte vibrates at its own value
impl Vibration for u8 {
    fn frequency(&self) -> f64 {
        *self as f64
    }
}

/// A string vibrates at the sum of its code points, a simplified gematria
impl Vibration for String {
    fn frequency(&self) -> f64 {
        self.chars().map(|c| c as u32 as f64).sum::<f64>()
    }
}

/// A byte slice vibrates at its spectral energy
impl Vibration for Vec<u8> {
    fn frequency(&self) -> f64 {
        Spectrum::from_bytes(self).energy()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_tone_vibrates() {
        let a440 = Waveform::pure(440.0); // concert A
        assert_eq!(a440.frequency(), 440.0);
        assert_eq!(a440.amplitude(), 1.0);
    }

    #[test]
    fn octaves_resonate() {
        // An octave is a 2:1 frequency ratio — the most fundamental correspondence
        let a4 = Waveform::pure(440.0);
        let a5 = Waveform::pure(880.0); // one octave up
        assert!(a4.resonates_with(&a5));
        assert!(a5.resonates_with(&a4));
    }

    #[test]
    fn fifths_resonate() {
        // A perfect fifth is a 3:2 ratio — harmony
        let c = Waveform::pure(261.63);
        let g = Waveform::pure(392.0); // ~3:2 ratio
        assert!(c.resonates_with(&g));
    }

    #[test]
    fn dissonant_frequencies_clash() {
        let a = Waveform::pure(440.0);
        let b = Waveform::pure(466.16); // A# — semitone, maximum dissonance
        assert!(!a.resonates_with(&b));
    }

    #[test]
    fn harmonize_consonant() {
        let a = Waveform::pure(440.0);
        let b = Waveform::pure(880.0);
        match harmonize(&a, &b) {
            HarmonicResult::Harmony(result) => {
                assert_eq!(result.amp, 2.0); // amplitudes add
            }
            HarmonicResult::Dissonance { .. } => panic!("Expected harmony"),
        }
    }

    #[test]
    fn harmonize_dissonant() {
        let a = Waveform::pure(440.0);
        let b = Waveform::pure(466.16);
        match harmonize(&a, &b) {
            HarmonicResult::Dissonance { beat_frequency, .. } => {
                assert!((beat_frequency - 26.16).abs() < 0.01);
            }
            HarmonicResult::Harmony(_) => panic!("Expected dissonance"),
        }
    }

    #[test]
    fn attune_shifts_frequency() {
        let wave = Waveform::pure(440.0);
        let attuned = attune(&wave, 880.0, 0.5); // halfway to octave
        assert!((attuned.freq - 660.0).abs() < 0.01);
    }

    #[test]
    fn spectrum_roundtrip() {
        let original = vec![72, 101, 114, 109, 101, 115]; // "Hermes" in ASCII
        let spectrum = Spectrum::from_bytes(&original);
        let restored = spectrum.to_bytes(original.len());
        assert_eq!(original, restored);
    }

    #[test]
    fn a_wrong_sign_reverses_time() {
        // An early bug gave [72, 115, 101, 109, 114, 101] back. It was blamed on
        // using half of the bins. It was the sign of the phase: conjugating every
        // bin plays the data backwards.
        let original = vec![72, 101, 114, 109, 101, 115];
        let mut spectrum = Spectrum::from_bytes(&original);
        spectrum.components.iter_mut().for_each(|w| w.phi = -w.phi);
        assert_eq!(spectrum.to_bytes(6), [72, 115, 101, 109, 114, 101]);
    }

    #[test]
    fn exact_transform_by_hand() {
        // The spectrum of an impulse is flat. The first bin is the sum.
        assert_eq!(ntt(&[1, 0, 0, 0]), Some(vec![1, 1, 1, 1]));
        assert_eq!(ntt(&[1, 2, 3, 4]).unwrap()[0], 10);
        // 7 has no proper power equal to 1, so 7^((p-1)/n) really has order n.
        for factor in [2, 3, 5, 17, 257, 65537] {
            assert_ne!(pow_mod(GENERATOR, (PRIME - 1) / factor, PRIME), 1);
        }
        assert_eq!(ntt(&[]), None);
        assert_eq!(ntt(&[1; 7]), None); // 7 does not divide p - 1
    }

    #[test]
    fn resonance_is_a_loose_test() {
        let base = Waveform::pure(1000.0);
        let passing = (0..100_000)
            .filter(|i| base.resonates_with(&Waveform::pure(1000.0 + *i as f64 / 100.0)))
            .count();
        assert!((72_000..74_000).contains(&passing), "{passing} of 100000");
    }

    #[test]
    fn spectrum_reveals_hidden_structure() {
        // A repeating pattern has a dominant frequency
        let pattern = vec![0u8, 255, 0, 255, 0, 255, 0, 255]; // pure oscillation
        let spectrum = Spectrum::from_bytes(&pattern);
        let dominant = spectrum.dominant().unwrap();
        // A pattern that repeats every 2 samples has frequency 0.5
        assert!((dominant.freq - 0.5).abs() < 0.01);
    }

    #[test]
    fn stillness_has_no_vibration() {
        let silence = Waveform::stillness();
        assert_eq!(silence.frequency(), 0.0);
        assert_eq!(silence.amplitude(), 0.0);
        // Sample at any time = 0 (no manifestation)
        assert_eq!(silence.sample(42.0), 0.0);
    }

    #[test]
    fn waveform_sampling() {
        let wave = Waveform::pure(1.0); // 1 Hz
                                        // At t=0: sin(0) = 0
        assert!(wave.sample(0.0).abs() < 1e-10);
        // At t=0.25: sin(π/2) = 1 (peak)
        assert!((wave.sample(0.25) - 1.0).abs() < 1e-10);
        // At t=0.5: sin(π) ≈ 0 (zero crossing)
        assert!(wave.sample(0.5).abs() < 1e-10);
    }

    #[test]
    fn string_vibration() {
        let upper = "HERMES".to_string();
        let lower = "hermes".to_string();
        assert_ne!(upper.frequency(), lower.frequency());
    }

    #[test]
    fn energy_reflects_complexity() {
        let simple = vec![0u8; 8]; // silence — no vibration
        let complex = vec![72, 101, 114, 109, 101, 115, 33, 42]; // varied data

        let simple_energy = Spectrum::from_bytes(&simple).energy();
        let complex_energy = Spectrum::from_bytes(&complex).energy();

        assert!(complex_energy > simple_energy);
    }
}
