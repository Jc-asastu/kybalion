// ============================================================================
// THE FIVE ATTACKS
//
// An audit broke version 0.1 in five ways. Each attack is written once, as a
// function that counts how often it works, and is then run twice:
//
//   - on the current code, where it must never work;
//   - on a minimal copy of the old code, where it must work. This is what shows
//     that the test would have caught the bug.
//
//   cargo test --test regression
// ============================================================================
#![cfg(not(target_arch = "wasm32"))]

use hermetic::composition::hermetic_hash::hermetic_hash;
use hermetic::composition::magnum_opus::{encipher, NONCE_LEN};
use hermetic::principles::correspondence::{AdditiveHomomorphism, Correspondence};
use hermetic::principles::generation::{Generation, KeyForge, KeySeed};
use hermetic::principles::polarity::Qubit;
use std::f64::consts::PI;

const TRIES: usize = 2000;

/// SplitMix64, so every run tries the same cases.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

/// What version 0.1 did, cut down to the lines that were wrong.
mod old {
    use super::*;

    /// magnum_opus.rs. The keystream depended on the intent only through this value,
    /// so two intents with the same essence had the same keystream.
    pub fn essence(key: &[u8], intent: &[u8]) -> Vec<f64> {
        let mut essence = vec![0.0f64; 32];
        let phi = (1.0 + 5.0f64.sqrt()) / 2.0;
        for (i, &byte) in key.iter().enumerate() {
            essence[i % 32] += byte as f64 * (phi * (i as f64 + 1.0)).sin();
        }
        for (i, &byte) in intent.iter().enumerate() {
            essence[(i + key.len()) % 32] += byte as f64 * (PI * (i as f64 + 1.0)).cos();
        }
        let lengths = (key.len() as f64 * intent.len() as f64).sqrt();
        for (i, value) in essence.iter_mut().enumerate() {
            *value += lengths * ((i as f64 + 1.0) * PI / 32.0).sin();
        }
        for _ in 0..7 {
            let previous = essence.clone();
            for i in 0..32 {
                essence[i] = (essence[i] + previous[(i + 1) % 32]).sin() * 100.0 + essence[i].cos() * 50.0;
            }
        }
        essence
    }

    /// correspondence.rs
    pub fn veil(k: u64, x: u64) -> u64 {
        x.wrapping_add(k)
    }

    /// polarity.rs, on (theta/pi, phi)
    pub fn hadamard((theta, phi): (f64, f64)) -> (f64, f64) {
        let near = |a: f64, b: f64| (a - b).abs() < 1e-10;
        if near(theta, 0.0) {
            (0.5, 0.0)
        } else if near(theta, 1.0) {
            (0.5, PI)
        } else if near(theta, 0.5) && near(phi, 0.0) {
            (0.0, 0.0)
        } else if near(theta, 0.5) && near(phi, PI) {
            (1.0, 0.0)
        } else {
            (1.0 - theta, PI - phi)
        }
    }

    /// generation.rs, one candidate
    pub fn forge(entropy: &[u8], _purpose: &str) -> Vec<u8> {
        (0..32)
            .map(|i| {
                let mixed = (entropy[i % entropy.len()] as u64)
                    .wrapping_add(i as u64 * 31)
                    .wrapping_mul(0x9e3779b97f4a7c15);
                (mixed >> (8 * (i % 8))) as u8
            })
            .collect()
    }

    /// The functions that the standard leaves to each math library.
    pub struct MathLibrary {
        pub sin: fn(f64) -> f64,
        pub cos: fn(f64) -> f64,
        pub ln: fn(f64) -> f64,
        pub atan2: fn(f64, f64) -> f64,
    }

    /// hermetic_hash.rs, all seven stages
    pub fn hash(input: &[u8], m: &MathLibrary) -> Vec<u8> {
        let (sin, cos) = (m.sin, m.cos);
        let phi = (1.0 + 5.0f64.sqrt()) / 2.0;
        let mut s = vec![0.0f64; 64];
        for (i, &byte) in input.iter().enumerate() {
            let (octave, b) = ((i / 64) as f64 + 1.0, byte as f64);
            s[i % 64] += b * sin(phi * octave);
            s[(i % 64 + 17) % 64] += b * cos(phi * (i as f64 + 1.0)) * 0.5;
            s[(i % 64 + 31) % 64] += b * sin(phi * (i as f64 + 2.0)) * 0.3;
            s[(i % 64 + 47) % 64] += b * cos(octave) * 0.2;
        }
        for (i, v) in s.iter_mut().enumerate() {
            *v += (input.len() as f64).sqrt() * PI * sin((i as f64 + 1.0) * PI / 64.0);
        }
        for _ in 0..3 {
            let p = s.clone();
            for i in 0..64 {
                s[i] += p[(i + 1) % 64] * 0.1 + p[(i + 63) % 64] * 0.1;
            }
        }
        let (magnitude, phase): (Vec<f64>, Vec<f64>) = (0..64)
            .map(|k| {
                let (mut re, mut im) = (0.0, 0.0);
                for (i, &v) in s.iter().enumerate() {
                    let angle = 2.0 * PI * k as f64 * i as f64 / 64.0;
                    re += v * cos(angle);
                    im -= v * sin(angle);
                }
                let (re, im) = (re / 64.0, im / 64.0);
                ((re * re + im * im).sqrt(), (m.atan2)(im, re))
            })
            .unzip();
        let mut s: Vec<f64> = (0..64)
            .map(|i| {
                let (mag, p, q) = (magnitude[i], phase[i], phase[(i + 1) % 64]);
                mag * sin(p + q) + mag.sqrt() * cos(p * PI) + (m.ln)(mag + 1.0) * sin(q)
            })
            .collect();
        for (round, reach) in [1, 7, 13, 19, 29, 37, 43].into_iter().enumerate() {
            let shift = (round as f64 + 1.0) * PI / 7.0;
            s = (0..64)
                .map(|i| {
                    let (previous, current) = (s[(i + 63) % 64], s[i]);
                    let (far, cross) = (s[(i + reach) % 64], s[63 - i]);
                    let cube = sin(far + current);
                    sin(current + shift) * 1000.0
                        + cos(previous * current.abs().max(0.001)) * 500.0
                        + cube * cube * cube * 250.0
                        + cos(cross * shift) * 125.0
                })
                .collect();
        }
        let mut d: Vec<f64> = (0..32)
            .map(|i| {
                let (above, below) = (s[i], s[i + 32]);
                sin(above * below.abs().max(0.001)) * 1000.0
                    + cos(above + below) * 500.0
                    + sin((above - below) * (above - below)) * 250.0
            })
            .collect();
        for (pass, reach) in [1, 3, 7, 11, 15, 19, 23].into_iter().enumerate() {
            let p = d.clone();
            for i in 0..32 {
                let (near, far) = (p[(i + reach) % 32], p[(i + 32 - reach) % 32]);
                d[i] = sin(d[i] + near) * 1000.0
                    + cos(d[i] * far.abs().max(0.001)) * 500.0
                    + sin((pass as f64 + 1.0) * d[i]) * 100.0;
            }
        }
        (0..32)
            .map(|i| {
                let folded = d[i].to_bits().to_le_bytes().iter().fold(0, |a, b| a ^ b);
                folded ^ (d[(i + 1) % 32].to_bits() >> ((i * 3) % 64)) as u8
            })
            .collect()
    }
}

// ============================================================================
// 1. Two intents, one keystream
// ============================================================================

/// Add 1 to a byte of the intent and take 1 from the byte 32 places later.
fn colliding_intents<K: PartialEq>(keystream: impl Fn(&[u8], &[u8]) -> K) -> usize {
    let mut r = Random(1);
    (0..TRIES)
        .filter(|_| {
            let key = r.bytes(16);
            let mut a = r.bytes(40);
            let at = r.next() as usize % 8;
            a[at] /= 2;
            a[at + 32] = a[at + 32] / 2 + 1;
            let mut b = a.clone();
            b[at] += 1;
            b[at + 32] -= 1;
            keystream(&key, &a) == keystream(&key, &b)
        })
        .count()
}

fn keystream(key: &[u8], intent: &[u8]) -> Vec<u8> {
    encipher(key, intent, &[0; NONCE_LEN], &[0; 64])
}

#[test]
fn attack_1_intents_do_not_collide() {
    assert_eq!(colliding_intents(keystream), 0);
    // The two readable intents of the audit: the same sentences in another order.
    let (p, q) = (
        b"ALLOW doctors to read this file.",
        b"NEVER share it with any insurer.",
    );
    let (pq, qp) = ([&p[..], q].concat(), [&q[..], p].concat());
    assert_eq!(old::essence(b"my_key", &pq), old::essence(b"my_key", &qp));
    assert_ne!(keystream(b"my_key", &pq), keystream(b"my_key", &qp));
}

#[test]
fn attack_1_works_on_the_old_cipher() {
    assert_eq!(colliding_intents(old::essence), TRIES);
}

// ============================================================================
// 2. A homomorphism that was not one
// ============================================================================

/// veil(a) + veil(b) is not veil(a + b).
fn broken_sums(veil: impl Fn(u64, u64) -> u64) -> usize {
    let mut r = Random(2);
    (0..TRIES)
        .filter(|_| {
            let (k, a, b) = (r.next() | 1, r.next(), r.next());
            veil(k, a).wrapping_add(veil(k, b)) != veil(k, a.wrapping_add(b))
        })
        .count()
}

#[test]
fn attack_2_the_veil_keeps_sums() {
    assert_eq!(
        broken_sums(|k, x| AdditiveHomomorphism::new(k).ascend(&x).unwrap()),
        0
    );
}

#[test]
fn attack_2_works_on_the_old_veil() {
    assert_eq!(broken_sums(old::veil), TRIES);
}

// ============================================================================
// 3. A Hadamard gate that was not one
// ============================================================================

type Bloch = (f64, f64, f64);

/// The gate must send (x, y, z) to (z, -y, x). `gate` takes theta/pi and phi.
fn wrong_hadamards(gate: impl Fn(f64, f64) -> (Bloch, Bloch)) -> usize {
    let mut r = Random(3);
    (0..TRIES)
        .filter(|_| {
            let ((x, y, z), (hx, hy, hz)) = gate(r.unit(), r.unit() * 2.0 * PI);
            (hx - z).hypot(hy + y).hypot(hz - x) > 1e-9
        })
        .count()
}

#[test]
fn attack_3_hadamard_is_right_everywhere() {
    let gate = |theta, phi| {
        let q = Qubit::from_bloch(theta * PI, phi);
        (q.bloch(), q.hadamard().bloch())
    };
    assert_eq!(wrong_hadamards(gate), 0);
}

#[test]
fn attack_3_works_on_the_old_hadamard() {
    let bloch = |(theta, phi): (f64, f64)| {
        let t = theta * PI;
        (t.sin() * phi.cos(), t.sin() * phi.sin(), t.cos())
    };
    let gate = |theta, phi| (bloch((theta, phi)), bloch(old::hadamard((theta, phi))));
    assert_eq!(wrong_hadamards(gate), TRIES);
}

/// Why one law is not enough: the old gate is its own inverse, as a Hadamard gate
/// should be. Only H X H = Z tells it apart.
#[test]
fn the_old_hadamard_passes_h_h_and_fails_h_x_h() {
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
    let x = |(theta, phi): (f64, f64)| (1.0 - theta, -phi);
    let mut r = Random(3);
    for _ in 0..TRIES {
        let state = (r.unit(), r.unit() * 2.0 * PI);
        assert!(near(old::hadamard(old::hadamard(state)), state));

        // Z keeps theta. The old H X H does not, except at the equator.
        let (theta, _) = old::hadamard(x(old::hadamard(state)));
        assert!((theta - (1.0 - state.0)).abs() < 1e-9);
    }
}

// ============================================================================
// 4. A forge that threw the seed away
// ============================================================================

/// Same key for another purpose, or for a seed that differs only after byte 32.
fn repeated_keys(forge: impl Fn(&[u8], &str) -> Vec<u8>) -> usize {
    let mut r = Random(4);
    (0..TRIES)
        .filter(|_| {
            let seed = r.bytes(40);
            let mut late = seed.clone();
            late[32 + r.next() as usize % 8] ^= 1;
            let key = forge(&seed, "seal letters");
            key == forge(&seed, "open doors") || key == forge(&late, "seal letters")
        })
        .count()
}

#[test]
fn attack_4_every_seed_byte_and_the_purpose_count() {
    let forge = |entropy: &[u8], purpose: &str| {
        KeyForge::new(32)
            .create(&KeySeed::new(entropy, purpose))
            .unwrap()
            .bytes
    };
    assert_eq!(repeated_keys(forge), 0);
}

#[test]
fn attack_4_works_on_the_old_forge() {
    assert_eq!(repeated_keys(old::forge), TRIES);
}

// ============================================================================
// 5. A hash that depended on the math library
// ============================================================================

#[test]
fn attack_5_works_on_the_old_hash() {
    // The same source with two math libraries: the platform's and the `libm` crate.
    let platform = old::MathLibrary {
        sin: f64::sin,
        cos: f64::cos,
        ln: f64::ln,
        atan2: f64::atan2,
    };
    let portable = old::MathLibrary {
        sin: libm::sin,
        cos: libm::cos,
        ln: libm::log,
        atan2: libm::atan2,
    };
    let mut r = Random(5);
    let different = (0..200)
        .filter(|i| {
            let input = r.bytes(1 + i % 100);
            old::hash(&input, &platform) != old::hash(&input, &portable)
        })
        .count();
    assert_eq!(different, 200);
}

#[test]
fn attack_5_no_floating_point_is_left() {
    // The other half of the answer is tests/kat.rs: fixed outputs, checked on
    // debug, release and WebAssembly.
    for source in [
        include_str!("../src/athanor.rs"),
        include_str!("../src/composition/hermetic_hash.rs"),
        include_str!("../src/composition/magnum_opus.rs"),
    ] {
        let code = source.lines().filter(|line| !line.trim_start().starts_with("//"));
        assert!(code.clone().count() > 5);
        for line in code {
            assert!(!line.contains("f64") && !line.contains("f32"), "{line}");
        }
    }
    assert_eq!(hermetic_hash(b"Thoth"), hermetic_hash(b"Thoth"));
}
