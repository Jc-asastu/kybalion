// ============================================================================
// VII. GENERATION — The Principle of Creation
// "Gender is in everything; everything has its Masculine and Feminine Principles;
//  Gender manifests on all planes."
//
// Reading: one force proposes, another decides. The generative force expands a
// seed into possibilities. The formative force keeps one that has the right form.
// Cryptography does exactly this when it derives a private key: expand a seed,
// reject what is out of range, take the first that fits.
//
// Laws:
//   G1. Both forces:       create(seed) = form(generate(seed))
//   G2. Form invents nothing: the creation is one of the possibilities, the first
//                          that satisfies the constraint
//   G3. The whole seed counts: change any bit of the entropy or of the purpose, and
//                          the key changes completely
//   G4. No ambiguity:      ("ab", "c") and ("a", "bc") are different seeds
//   G5. The form is kept:  a key forged below an order n is in 1..n
//
// G1 is trivial: it is the default method, and it fails only if somebody overrides
// it badly. G3 and G4 hold as far as the athanor mixes, which the analysis measures
// and nobody has proved.
//
// An earlier forge ignored the purpose, let each key byte depend on a single seed
// byte, and formed the key by picking the most varied of 16 candidates. That last
// step was harmful: random keys repeat bytes, and the chosen ones hardly ever did.
//
// Emergence, at the end of this file, is a definition and not a law: "transcends"
// means the result has a listed property that neither input has.
// ============================================================================

use super::vibration::{mul_mod, pow_mod};
use crate::athanor::{Athanor, Domain};
use crate::composition::to_hex;
use std::fmt;

/// Two forces, one creation. See the laws at the top of this file.
pub trait Generation: fmt::Debug {
    type Seed;
    type Possibility;
    type Creation;

    /// Generative: expand the seed into possibilities.
    fn generate(&self, seed: &Self::Seed) -> Vec<Self::Possibility>;

    /// Formative: keep one, or none if nothing fits.
    fn form(&self, possibilities: &[Self::Possibility]) -> Option<Self::Creation>;

    fn create(&self, seed: &Self::Seed) -> Option<Self::Creation> {
        self.form(&self.generate(seed))
    }
}

/// Things that combine into a new thing of the same kind.
pub trait Emergent: fmt::Debug + Clone {
    fn emerge(a: &Self, b: &Self) -> Self;

    /// Does the result have a property that neither input has?
    fn transcends(result: &Self, a: &Self, b: &Self) -> bool;
}

// ============================================================================
// KEY FORGE
// ============================================================================

/// Derives keys from a seed.
#[derive(Debug, Clone)]
pub struct KeyForge {
    key_length: usize,
    /// Big-endian upper bound (not included), without leading zeros.
    order: Option<Vec<u8>>,
}

impl KeyForge {
    /// Symmetric keys of `key_length` bytes. Every byte string is a valid key, so the
    /// formative force has nothing to reject and takes the first candidate.
    pub fn new(key_length: usize) -> Self {
        Self {
            key_length,
            order: None,
        }
    }

    /// Keys that are whole numbers from 1 to `order - 1`, big-endian, as elliptic
    /// curves need. Numbers outside the range are rejected, never reduced: reducing
    /// would make small keys more likely.
    pub fn below(order: &[u8]) -> Self {
        let zeros = order.iter().take_while(|&&b| b == 0).count();
        let order = &order[zeros..];
        Self {
            key_length: order.len(),
            order: Some(order.to_vec()),
        }
    }

    fn is_valid(&self, key: &[u8]) -> bool {
        match &self.order {
            None => true,
            // Same length, big-endian: byte order is number order.
            Some(order) => key.iter().any(|&b| b != 0) && key < &order[..],
        }
    }
}

/// What a key grows from.
#[derive(Debug, Clone)]
pub struct KeySeed {
    pub entropy: Vec<u8>,
    /// What the key is for. Different purposes give unrelated keys.
    pub purpose: String,
}

impl KeySeed {
    pub fn new(entropy: &[u8], purpose: &str) -> Self {
        Self {
            entropy: entropy.to_vec(),
            purpose: purpose.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedKey {
    pub bytes: Vec<u8>,
    /// How many candidates were rejected before this one
    pub generation: usize,
}

impl fmt::Display for GeneratedKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Key(gen={}): {}", self.generation, to_hex(&self.bytes))
    }
}

impl Generation for KeyForge {
    type Seed = KeySeed;
    type Possibility = Vec<u8>;
    type Creation = GeneratedKey;

    /// Each candidate depends on the entropy, the purpose, the kind of key wanted
    /// and its own number. With an order, candidates are cut to its bit length, so
    /// at least one in four fits and 128 all failing has odds below 10^-15.
    fn generate(&self, seed: &KeySeed) -> Vec<Vec<u8>> {
        let (count, order) = match &self.order {
            None => (1, &[][..]),
            Some(order) => (128, &order[..]),
        };
        let length = (self.key_length as u64).to_le_bytes();
        (0..count as u64)
            .map(|number| {
                let parts = [
                    &seed.entropy[..],
                    seed.purpose.as_bytes(),
                    order,
                    &length,
                    &number.to_le_bytes(),
                ];
                let mut key = vec![0; self.key_length];
                Athanor::of_parts(Domain::Forge, &parts).stream().xor(&mut key);
                if let Some(top) = order.first() {
                    key[0] &= 0xff >> top.leading_zeros();
                }
                key
            })
            .collect()
    }

    fn form(&self, possibilities: &[Vec<u8>]) -> Option<GeneratedKey> {
        let generation = possibilities.iter().position(|key| self.is_valid(key))?;
        Some(GeneratedKey {
            bytes: possibilities[generation].clone(),
            generation,
        })
    }
}

// ============================================================================
// EMERGENT NUMBER
// ============================================================================

/// A number with a list of named properties. Adding two numbers can give one with a
/// property that neither had: 2 + 2 = 4 is a perfect square and 2 is not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmergentNumber {
    pub value: u64,
    pub properties: Vec<&'static str>,
}

impl EmergentNumber {
    pub fn new(value: u64) -> Self {
        let tests: [(&str, bool); 8] = [
            ("void", value == 0),
            ("unity", value == 1),
            ("prime", is_prime(value)),
            ("perfect_square", value > 0 && value.isqrt().pow(2) == value),
            ("even", value > 0 && value.is_multiple_of(2)),
            ("odd", value % 2 == 1),
            ("fibonacci", is_fibonacci(value)),
            ("divisible_by_9", value > 0 && value.is_multiple_of(9)),
        ];
        let properties = tests.iter().filter(|t| t.1).map(|t| t.0).collect();
        Self { value, properties }
    }

    pub fn has_property(&self, property: &str) -> bool {
        self.properties.contains(&property)
    }
}

/// Miller-Rabin. With the first twelve primes as bases it is exact below 3.1 * 10^23,
/// which covers every u64.
fn is_prime(n: u64) -> bool {
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if n < 2 {
        return false;
    }
    if let Some(p) = BASES.iter().find(|&p| n.is_multiple_of(*p)) {
        return n == *p;
    }
    let twos = (n - 1).trailing_zeros();
    BASES.iter().all(|&base| {
        let mut x = pow_mod(base, (n - 1) >> twos, n);
        if x == 1 {
            return true;
        }
        for _ in 1..twos {
            if x == n - 1 {
                return true;
            }
            x = mul_mod(x, x, n);
        }
        x == n - 1
    })
}

fn is_fibonacci(n: u64) -> bool {
    let (mut a, mut b) = (1u64, 2u64);
    while a < n {
        (a, b) = (b, a.saturating_add(b));
    }
    a == n
}

impl Emergent for EmergentNumber {
    /// Addition modulo 2^64
    fn emerge(a: &Self, b: &Self) -> Self {
        Self::new(a.value.wrapping_add(b.value))
    }

    fn transcends(result: &Self, a: &Self, b: &Self) -> bool {
        let is_new = |p: &&str| !a.has_property(p) && !b.has_property(p);
        result.properties.iter().any(is_new)
    }
}

impl fmt::Display for EmergentNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} [{}]", self.value, self.properties.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_and_two_make_a_square() {
        let two = EmergentNumber::new(2);
        let four = EmergentNumber::emerge(&two, &two);
        assert_eq!(two.properties, ["prime", "even", "fibonacci"]);
        assert_eq!(four.properties, ["perfect_square", "even"]);
        assert!(EmergentNumber::transcends(&four, &two, &two));
        assert!(!EmergentNumber::transcends(&two, &two, &two));
    }

    #[test]
    fn properties_agree_with_the_slow_way() {
        let mut fibonacci = vec![1u64, 2];
        while let Some(next) = fibonacci[fibonacci.len() - 2].checked_add(*fibonacci.last().unwrap()) {
            fibonacci.push(next);
        }
        for n in 0..5000 {
            let number = EmergentNumber::new(n);
            assert_eq!(number.has_property("prime"), n > 1 && (2..n).all(|d| n % d != 0));
            assert_eq!(number.has_property("fibonacci"), fibonacci.contains(&n));
            assert_eq!(number.has_property("perfect_square"), (1..=n).any(|r| r * r == n));
        }
        // The old formula overflowed here.
        for &f in &fibonacci {
            assert!(EmergentNumber::new(f).has_property("fibonacci"), "{f}");
        }
        assert!(EmergentNumber::new((u32::MAX as u64).pow(2)).has_property("perfect_square"));
        assert!(EmergentNumber::new(18_446_744_073_709_551_557).has_property("prime"));
        assert!(!EmergentNumber::new(u64::MAX).has_property("prime"));
        // Strong pseudoprime to the first nine prime bases.
        assert!(!EmergentNumber::new(3_825_123_056_546_413_051).has_property("prime"));
    }

    #[test]
    fn an_impossible_order_forges_nothing() {
        let seed = KeySeed::new(b"seed", "purpose");
        for order in [&[][..], &[0], &[1], &[0, 0, 1]] {
            assert_eq!(KeyForge::below(order).create(&seed), None);
        }
        assert_eq!(KeyForge::below(&[0, 2]).create(&seed).unwrap().bytes, [1]);
    }
}
