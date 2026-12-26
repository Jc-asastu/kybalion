// ============================================================================
// II. CORRESPONDENCE — The Principle of Homomorphism
// "As above, so below; as below, so above."
//
// Reading: a map between two planes that keeps their structure. Acting below and
// then ascending gives the same as ascending and then acting above. That is the
// definition of a homomorphism.
//
// Laws:
//   C1. Structure is kept:   ascend(x . y) = ascend(x) * ascend(y)     (Homomorphism)
//   C2. The way back:        descend(ascend(x)) = x, when descend answers
//   C3. Composing two homomorphisms that agree on the middle plane gives another.
//
// C1 and C2 are independent. Gematria obeys C1 and has no way back. A shift
// x -> x + k obeys C2 and breaks C1: (a+k) + (b+k) is not (a+b)+k unless k = 0.
// An earlier version of this file called that shift a homomorphism.
//
// The Gap is what the way up loses. For a homomorphism it has a size: the number
// of values that ascend to zero (the kernel). One means nothing is lost.
//
// A homomorphism is not homomorphic encryption. Homomorphic encryption is a
// cipher, with a key and a security definition, whose decryption undoes operations
// done on ciphertexts. The map x -> k*x below hides nothing: one known pair with
// an odd x gives away k. See `one_known_pair_reveals_the_veil`.
// ============================================================================

use std::fmt::Debug;
use std::marker::PhantomData;

/// A pair of maps between two planes.
pub trait Correspondence<Above, Below> {
    /// Why a map could not answer: what is lost between planes.
    type Gap: Debug;

    /// "As below, so above"
    fn ascend(&self, below: &Below) -> Result<Above, Self::Gap>;

    /// "As above, so below"
    fn descend(&self, above: &Above) -> Result<Below, Self::Gap>;

    /// Law C2 for one value.
    fn verify_roundtrip(&self, below: &Below) -> Result<bool, Self::Gap>
    where
        Below: PartialEq,
    {
        Ok(self.descend(&self.ascend(below)?)? == *below)
    }
}

/// A correspondence that keeps an operation.
pub trait Homomorphism<Above, Below>: Correspondence<Above, Below> {
    /// The operation on the plane above.
    fn join_above(&self, x: &Above, y: &Above) -> Above;

    /// The operation on the plane below.
    fn join_below(&self, x: &Below, y: &Below) -> Below;

    /// Law C1 for one pair.
    fn preserves(&self, x: &Below, y: &Below) -> Result<bool, Self::Gap>
    where
        Above: PartialEq,
    {
        let joined_then_raised = self.ascend(&self.join_below(x, y))?;
        let raised_then_joined = self.join_above(&self.ascend(x)?, &self.ascend(y)?);
        Ok(joined_then_raised == raised_then_joined)
    }
}

/// Two correspondences in a row, through a middle plane `B`.
pub struct ComposedCorrespondence<C1, C2, B> {
    pub first: C1,  // A <-> B
    pub second: C2, // B <-> C
    _bridge: PhantomData<B>,
}

impl<C1, C2, B> ComposedCorrespondence<C1, C2, B> {
    pub fn new(first: C1, second: C2) -> Self {
        Self {
            first,
            second,
            _bridge: PhantomData,
        }
    }
}

impl<A, B, C, C1, C2> Correspondence<A, C> for ComposedCorrespondence<C1, C2, B>
where
    C1: Correspondence<A, B>,
    C2: Correspondence<B, C>,
{
    type Gap = CompositionGap<C1::Gap, C2::Gap>;

    fn ascend(&self, c: &C) -> Result<A, Self::Gap> {
        let b = self.second.ascend(c).map_err(CompositionGap::Second)?;
        self.first.ascend(&b).map_err(CompositionGap::First)
    }

    fn descend(&self, a: &A) -> Result<C, Self::Gap> {
        let b = self.first.descend(a).map_err(CompositionGap::First)?;
        self.second.descend(&b).map_err(CompositionGap::Second)
    }
}

/// Holds when both maps use the same operation on the middle plane. The types do
/// not check that; law C3 does.
impl<A, B, C, C1, C2> Homomorphism<A, C> for ComposedCorrespondence<C1, C2, B>
where
    C1: Homomorphism<A, B>,
    C2: Homomorphism<B, C>,
{
    fn join_above(&self, x: &A, y: &A) -> A {
        self.first.join_above(x, y)
    }

    fn join_below(&self, x: &C, y: &C) -> C {
        self.second.join_below(x, y)
    }
}

#[derive(Debug)]
pub enum CompositionGap<G1: Debug, G2: Debug> {
    First(G1),
    Second(G2),
}

// ============================================================================
// CONCRETE CORRESPONDENCES
// ============================================================================

/// A number and its eight little-endian bytes. Nothing is lost either way.
pub struct NumericBinaryCorrespondence;

impl Correspondence<u64, [u8; 8]> for NumericBinaryCorrespondence {
    type Gap = std::convert::Infallible;

    fn ascend(&self, bytes: &[u8; 8]) -> Result<u64, Self::Gap> {
        Ok(u64::from_le_bytes(*bytes))
    }

    fn descend(&self, number: &u64) -> Result<[u8; 8], Self::Gap> {
        Ok(number.to_le_bytes())
    }
}

/// Hebrew gematria: a word and the sum of its letters.
///
/// A real homomorphism, and an old one: joining two words adds their values.
///
/// It is many-to-one, so there is no single way back. That does not make it a
/// one-way function. Finding some word with a given value takes no effort (spend
/// the value on the largest letters first), and every anagram is a collision. The
/// likeness to a cryptographic hash stops at "many-to-one".
pub struct HebrewGematria;

impl Correspondence<u64, String> for HebrewGematria {
    type Gap = GematriaError;

    /// Word to number.
    fn ascend(&self, word: &String) -> Result<u64, Self::Gap> {
        word.chars()
            .map(|ch| hebrew_letter_value(ch).ok_or(GematriaError::UnknownLetter(ch)))
            .sum()
    }

    /// Number to word. Many words share a value, so the number alone cannot say
    /// which one was meant.
    fn descend(&self, _number: &u64) -> Result<String, Self::Gap> {
        Err(GematriaError::DescentRequiresContext)
    }
}

/// Words under concatenation, numbers under addition.
impl Homomorphism<u64, String> for HebrewGematria {
    fn join_above(&self, x: &u64, y: &u64) -> u64 {
        x + y
    }

    fn join_below(&self, x: &String, y: &String) -> String {
        format!("{x}{y}")
    }
}

#[derive(Debug, PartialEq)]
pub enum GematriaError {
    UnknownLetter(char),
    DescentRequiresContext,
}

/// Standard gematria. Final forms count the same as their letters.
pub fn hebrew_letter_value(ch: char) -> Option<u64> {
    Some(match ch {
        'א' => 1,
        'ב' => 2,
        'ג' => 3,
        'ד' => 4,
        'ה' => 5,
        'ו' => 6,
        'ז' => 7,
        'ח' => 8,
        'ט' => 9,
        'י' => 10,
        'כ' | 'ך' => 20,
        'ל' => 30,
        'מ' | 'ם' => 40,
        'נ' | 'ן' => 50,
        'ס' => 60,
        'ע' => 70,
        'פ' | 'ף' => 80,
        'צ' | 'ץ' => 90,
        'ק' => 100,
        'ר' => 200,
        'ש' => 300,
        'ת' => 400,
        _ => return None,
    })
}

/// The veil: multiply by a fixed number, modulo 2^64.
///
/// For every veil, `veil*(a + b) = veil*a + veil*b`, so the map is a homomorphism
/// of addition. The way back exists only when the veil is odd, because only odd
/// numbers have an inverse modulo 2^64. With an even veil several values ascend to
/// the same place, and [`KernelGap`] says how many.
#[derive(Debug, Clone, Copy)]
pub struct AdditiveHomomorphism {
    pub veil: u64,
}

/// The way back is ambiguous: 2^`log2_size` values share each image.
#[derive(Debug, PartialEq)]
pub struct KernelGap {
    pub log2_size: u32,
}

impl AdditiveHomomorphism {
    pub fn new(veil: u64) -> Self {
        Self { veil }
    }
}

/// Inverse of an odd number modulo 2^64, by Newton's iteration. `a` is its own
/// inverse modulo 8, and each step doubles the number of correct bits: 3, 6, 12,
/// 24, 48, 96.
fn inverse_mod_2_64(a: u64) -> u64 {
    (0..5).fold(a, |x, _| x.wrapping_mul(2u64.wrapping_sub(a.wrapping_mul(x))))
}

impl Correspondence<u64, u64> for AdditiveHomomorphism {
    type Gap = KernelGap;

    fn ascend(&self, below: &u64) -> Result<u64, Self::Gap> {
        Ok(below.wrapping_mul(self.veil))
    }

    fn descend(&self, above: &u64) -> Result<u64, Self::Gap> {
        match self.veil.trailing_zeros() {
            0 => Ok(above.wrapping_mul(inverse_mod_2_64(self.veil))),
            log2_size => Err(KernelGap { log2_size }),
        }
    }
}

/// Addition modulo 2^64 on both planes.
impl Homomorphism<u64, u64> for AdditiveHomomorphism {
    fn join_above(&self, x: &u64, y: &u64) -> u64 {
        x.wrapping_add(*y)
    }

    fn join_below(&self, x: &u64, y: &u64) -> u64 {
        x.wrapping_add(*y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hebrew_gematria_word() {
        // אמת (Emet, truth) = 1 + 40 + 400
        assert_eq!(HebrewGematria.ascend(&"אמת".into()), Ok(441));
        assert_eq!(
            HebrewGematria.ascend(&"abc".into()),
            Err(GematriaError::UnknownLetter('a'))
        );
    }

    #[test]
    fn veil_by_hand() {
        let veil = AdditiveHomomorphism::new(7);
        assert_eq!(veil.ascend(&3).unwrap() + veil.ascend(&5).unwrap(), 56);
        assert_eq!(veil.ascend(&8), Ok(56));
        assert_eq!(veil.descend(&56), Ok(8));
    }

    #[test]
    fn an_even_veil_has_no_way_back() {
        // 12 = 4 * 3: x and x + 2^62 ascend to the same value.
        let veil = AdditiveHomomorphism::new(12);
        assert_eq!(veil.ascend(&5), veil.ascend(&(5 + (1 << 62))));
        assert_eq!(veil.descend(&60), Err(KernelGap { log2_size: 2 }));
        // The zero veil sends everything to zero.
        assert_eq!(
            AdditiveHomomorphism::new(0).descend(&0),
            Err(KernelGap { log2_size: 64 })
        );
    }

    #[test]
    fn one_known_pair_reveals_the_veil() {
        // Homomorphism is not encryption: divide and the key is yours.
        let secret = AdditiveHomomorphism::new(0xdead_beef_1234_5679);
        let (known, veiled) = (31, secret.ascend(&31).unwrap());
        assert_eq!(veiled.wrapping_mul(inverse_mod_2_64(known)), secret.veil);
    }
}
