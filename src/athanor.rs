// ============================================================================
// THE ATHANOR — one furnace for the hash, the cipher, the forge and the chain
//
// A sponge over a 1024-bit ARX permutation. Integers only: the same input gives
// the same output on every platform. No dependencies, no allocation.
//
// The seven alchemical stages:
//
//   I.   CALCINATION   Mentalism       bytes are padded and XORed into the rate
//   II.  DISSOLUTION   Vibration       each column of four words is mixed
//   III. SEPARATION    Polarity        words that met in a column are set apart
//   IV.  CONJUNCTION   Generation      the new neighbours are mixed
//   V.   FERMENTATION  Rhythm          II-IV repeat for 14 rounds, each with its beat
//   VI.  DISTILLATION  Correspondence  the rate is folded, above onto below
//   VII. COAGULATION   Causality       words become bytes
//
// The names label the stages. They are not the reason the stages mix well: the
// mixing function is G from BLAKE2b (RFC 7693, section 3.1) with the message
// words left out. "Vibration" in stage II is a metaphor. Nothing is decomposed
// into frequencies here. Kybalion has the exact transform, apart from this file.
//
// Research artifact. Nobody has cryptanalysed this construction.
// ============================================================================

use core::ops::Range;

/// The furnace holds sixteen 64-bit words.
pub type State = [u64; 16];

/// Bytes absorbed or squeezed per firing (512 bits).
/// The other 512 bits are the capacity: input never touches them directly.
pub const RATE: usize = 64;

/// Rounds per firing: twice seven.
pub const ROUNDS: usize = 14;

const RHYTHMS: usize = 12;
const CAUSAL: usize = 13;

/// The seven components of the state, one per principle.
///
/// These are names for groups of words. After one firing every word depends on
/// every other, so the components are labels on the state, not separate engines.
/// Essence and veil are the rate; the other five are the capacity.
pub const COMPONENTS: [(&str, &str, Range<usize>); 7] = [
    ("essence", "Mentalism", 0..4),
    ("veil", "Correspondence", 4..8),
    ("spectrum", "Vibration", 8..10),
    ("poles", "Polarity", 10..12),
    ("rhythms", "Rhythm", RHYTHMS..13),
    ("causal", "Causality", CAUSAL..14),
    ("seeds", "Generation", 14..16),
];

/// What the furnace is being used for. Each use starts from a different
/// capacity, so the same bytes never mean two things.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u64)]
pub enum Domain {
    Hash = 1,
    Keystream = 2,
    Tag = 3,
    Forge = 4,
    Cause = 5,
}

/// Starting capacity: the first 64 bits of the fractional parts of the square
/// roots of 2, 3, 5, 7, 11, 13, 17 and 19 (the BLAKE2b and SHA-512 constants).
const IV: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];

/// The BLAKE2b mixing function on four words of the state.
fn mix(s: &mut State, a: usize, b: usize, c: usize, d: usize) {
    s[a] = s[a].wrapping_add(s[b]);
    s[d] = (s[d] ^ s[a]).rotate_right(32);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(24);
    s[a] = s[a].wrapping_add(s[b]);
    s[d] = (s[d] ^ s[a]).rotate_right(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(63);
}

/// II. Dissolution: mix each column.
fn dissolve(s: &mut State) {
    for column in 0..4 {
        mix(s, column, column + 4, column + 8, column + 12);
    }
}

/// III. Separation: who sits in each column next. Row `r` shifts by `r`, so no
/// two words that met in dissolution meet again in conjunction.
fn separate(column: usize, row: usize) -> usize {
    4 * row + (column + row) % 4
}

/// IV. Conjunction: mix the separated words.
fn conjoin(s: &mut State) {
    for column in 0..4 {
        mix(
            s,
            separate(column, 0),
            separate(column, 1),
            separate(column, 2),
            separate(column, 3),
        );
    }
}

/// The beat of a round: multiples of the golden ratio constant. All different,
/// so no two rounds are the same map and the four columns are never symmetric.
fn beat(round: usize) -> u64 {
    (round as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15)
}

/// V. Fermentation: one firing of the furnace. A bijection of the state.
///
/// The number of rounds is a parameter so the analysis can weaken it. Everything
/// else uses [`ROUNDS`].
pub fn ferment(s: &mut State, rounds: usize) {
    for round in 0..rounds {
        s[RHYTHMS] ^= beat(round);
        dissolve(s);
        conjoin(s);
    }
}

/// VI. Distillation: fold the rate onto itself, essence (above) with veil (below).
fn distill(s: &State) -> [u64; 4] {
    core::array::from_fn(|i| s[i] ^ s[i + 4])
}

/// VII. Coagulation: words to bytes, little-endian.
fn coagulate(words: [u64; 4]) -> [u8; 32] {
    let mut stone = [0u8; 32];
    for (bytes, word) in stone.chunks_exact_mut(8).zip(words) {
        bytes.copy_from_slice(&word.to_le_bytes());
    }
    stone
}

/// The furnace while it is being fed.
#[derive(Clone)]
pub struct Athanor {
    state: State,
    filled: usize,
}

impl Athanor {
    pub fn new(domain: Domain) -> Self {
        let mut state = [0; 16];
        state[8..].copy_from_slice(&IV);
        state[CAUSAL] ^= domain as u64;
        Self { state, filled: 0 }
    }

    /// Start from a list of parts, encoded so that different lists never give the
    /// same bytes: the number of parts, then each part's length and content. All
    /// numbers are 64-bit little-endian.
    pub fn of_parts(domain: Domain, parts: &[&[u8]]) -> Self {
        let mut furnace = Self::new(domain);
        furnace.calcinate(&(parts.len() as u64).to_le_bytes());
        for part in parts {
            furnace.calcinate(&(part.len() as u64).to_le_bytes());
            furnace.calcinate(part);
        }
        furnace
    }

    fn feed(&mut self, at: usize, byte: u8) {
        self.state[at / 8] ^= (byte as u64) << (8 * (at % 8));
    }

    /// I. Calcination: XOR bytes into the rate, firing each time it fills.
    pub fn calcinate(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.feed(self.filled, byte);
            self.filled += 1;
            if self.filled == RATE {
                ferment(&mut self.state, ROUNDS);
                self.filled = 0;
            }
        }
    }

    /// Close the vessel: pad (0x01, zeros, 0x80; one byte 0x81 if only one is
    /// left) and fire. Padding is always added, so it can always be undone.
    fn close(mut self) -> State {
        self.feed(self.filled, 0x01);
        self.feed(RATE - 1, 0x80);
        ferment(&mut self.state, ROUNDS);
        self.state
    }

    /// Finish with stages VI and VII: a 256-bit stone.
    pub fn stone(self) -> [u8; 32] {
        coagulate(distill(&self.close()))
    }

    /// Finish with an endless stream, read from the rate 64 bytes per firing.
    pub fn stream(self) -> Stream {
        Stream {
            state: self.close(),
            read: 0,
        }
    }
}

/// The furnace while it is being drained.
#[derive(Clone)]
pub struct Stream {
    state: State,
    read: usize,
}

impl Stream {
    /// XOR the next bytes of the stream into `data`.
    pub fn xor(&mut self, data: &mut [u8]) {
        for byte in data {
            if self.read == RATE {
                ferment(&mut self.state, ROUNDS);
                self.read = 0;
            }
            *byte ^= (self.state[self.read / 8] >> (8 * (self.read % 8))) as u8;
            self.read += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_cover_the_state_once() {
        let words: Vec<usize> = COMPONENTS.iter().flat_map(|c| c.2.clone()).collect();
        assert_eq!(words, (0..16).collect::<Vec<_>>());
    }

    #[test]
    fn separation_sets_every_pair_apart() {
        // Two words that share a column in stage II never share one in stage IV.
        for column in 0..4 {
            let met: Vec<usize> = (0..4).map(|row| separate(column, row) % 4).collect();
            for row in 0..4 {
                assert!(!met[row + 1..].contains(&met[row]));
            }
        }
    }

    #[test]
    fn mixing_function_matches_a_hand_computed_case() {
        // a=1, b=c=d=0. First half: d=2^32, c=2^32, b=0x100. Second half: a=0x101,
        // d=(0x1_0000_0101 >>> 16), c=2^32+d, b=((0x100 ^ c) <<< 1).
        let mut s = [0; 16];
        s[0] = 1;
        mix(&mut s, 0, 4, 8, 12);
        assert_eq!(s[0], 0x0000_0000_0000_0101);
        assert_eq!(s[12], 0x0101_0000_0001_0000);
        assert_eq!(s[8], 0x0101_0001_0001_0000);
        assert_eq!(s[4], 0x0202_0002_0002_0200);
    }

    #[test]
    fn beats_are_all_different() {
        for a in 0..ROUNDS {
            assert_ne!(beat(a), 0);
            for b in 0..a {
                assert_ne!(beat(a), beat(b));
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    mod laws {
        use super::*;
        use proptest::prelude::*;

        fn unmix(s: &mut State, a: usize, b: usize, c: usize, d: usize) {
            s[b] = s[b].rotate_left(63) ^ s[c];
            s[c] = s[c].wrapping_sub(s[d]);
            s[d] = s[d].rotate_left(16) ^ s[a];
            s[a] = s[a].wrapping_sub(s[b]);
            s[b] = s[b].rotate_left(24) ^ s[c];
            s[c] = s[c].wrapping_sub(s[d]);
            s[d] = s[d].rotate_left(32) ^ s[a];
            s[a] = s[a].wrapping_sub(s[b]);
        }

        fn unferment(s: &mut State, rounds: usize) {
            for round in (0..rounds).rev() {
                for c in 0..4 {
                    unmix(s, separate(c, 0), separate(c, 1), separate(c, 2), separate(c, 3));
                }
                for c in 0..4 {
                    unmix(s, c, c + 4, c + 8, c + 12);
                }
                s[RHYTHMS] ^= beat(round);
            }
        }

        proptest! {
            #![proptest_config(ProptestConfig::with_cases(4096))]

            #[test]
            fn fermentation_can_be_undone(start: State, rounds in 0..=ROUNDS) {
                let mut s = start;
                ferment(&mut s, rounds);
                unferment(&mut s, rounds);
                prop_assert_eq!(s, start);
            }

            #[test]
            fn distillation_is_a_homomorphism_of_xor(a: State, b: State) {
                let joined: State = core::array::from_fn(|i| a[i] ^ b[i]);
                let apart: [u64; 4] = core::array::from_fn(|i| distill(&a)[i] ^ distill(&b)[i]);
                prop_assert_eq!(distill(&joined), apart);
            }

            #[test]
            fn all_seven_components_reach_the_output(start: State, bit in 0..64u32) {
                let mut base = start;
                ferment(&mut base, ROUNDS);
                for (name, _, words) in COMPONENTS {
                    for word in words {
                        let mut s = start;
                        s[word] ^= 1 << bit;
                        ferment(&mut s, ROUNDS);
                        let flipped: u32 = (0..8).map(|i| (s[i] ^ base[i]).count_ones()).sum();
                        // 512 fair coins fall outside 256 +- 100 once in 10^18.
                        prop_assert!((156..=356).contains(&flipped), "{} {}", name, flipped);
                    }
                }
            }

            #[test]
            fn feeding_in_pieces_changes_nothing(
                bytes in prop::collection::vec(any::<u8>(), 0..300),
                cut in 0..300usize,
            ) {
                let cut = cut.min(bytes.len());
                let mut whole = Athanor::new(Domain::Hash);
                whole.calcinate(&bytes);
                let mut pieces = Athanor::new(Domain::Hash);
                pieces.calcinate(&bytes[..cut]);
                pieces.calcinate(&bytes[cut..]);
                prop_assert_eq!(whole.stone(), pieces.stone());
            }

            #[test]
            fn moving_a_boundary_between_parts_changes_the_output(
                bytes in prop::collection::vec(any::<u8>(), 1..150),
                a in 0..150usize,
                b in 0..150usize,
            ) {
                let (a, b) = (a % (bytes.len() + 1), b % (bytes.len() + 1));
                prop_assume!(a != b);
                let at = |cut: usize| {
                    Athanor::of_parts(Domain::Tag, &[&bytes[..cut], &bytes[cut..]]).stone()
                };
                prop_assert_ne!(at(a), at(b));
                prop_assert_ne!(at(a), Athanor::of_parts(Domain::Tag, &[&bytes]).stone());
            }

            #[test]
            fn padding_tells_trailing_bytes_apart(
                bytes in prop::collection::vec(any::<u8>(), 0..200),
                zeros in 1..130usize,
            ) {
                // The inputs a careless padding confuses: extra zeros, or the
                // padding bytes themselves.
                let stone = |b: &[u8]| {
                    let mut f = Athanor::new(Domain::Hash);
                    f.calcinate(b);
                    f.stone()
                };
                let mut longer = bytes.clone();
                longer.resize(bytes.len() + zeros, 0);
                prop_assert_ne!(stone(&bytes), stone(&longer));
                let mut padded = bytes.clone();
                padded.push(0x01);
                prop_assert_ne!(stone(&bytes), stone(&padded));
                padded.resize(padded.len().next_multiple_of(RATE), 0);
                *padded.last_mut().unwrap() ^= 0x80;
                prop_assert_ne!(stone(&bytes), stone(&padded));
            }

            #[test]
            fn domains_never_share_an_output(bytes in prop::collection::vec(any::<u8>(), 0..100)) {
                let all = [Domain::Hash, Domain::Keystream, Domain::Tag, Domain::Forge, Domain::Cause]
                    .map(|d| Athanor::of_parts(d, &[&bytes]).stone());
                for i in 0..all.len() {
                    prop_assert!(!all[i + 1..].contains(&all[i]));
                }
            }
        }
    }
}
