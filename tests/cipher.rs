// ============================================================================
// THE MAGNUM OPUS, ON RANDOM CASES
//
// What the cipher promises, and two things that it does not.
//
//   cargo test --test cipher
// ============================================================================
#![cfg(not(target_arch = "wasm32"))]

use hermetic::composition::magnum_opus::*;
use proptest::prelude::*;

fn bytes(max: usize) -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 0..max)
}

type Nonce = [u8; NONCE_LEN];

fn flip(bytes: &mut [u8], bit: prop::sample::Index) {
    let bit = bit.index(bytes.len() * 8);
    bytes[bit / 8] ^= 1 << (bit % 8);
}

/// 512 fair coins fall outside 256 +- 100 about once in 10^18 throws.
fn unrelated(a: &[u8], b: &[u8]) -> bool {
    assert_eq!((a.len(), b.len()), (64, 64));
    let apart: u32 = a.iter().zip(b).map(|(x, y)| (x ^ y).count_ones()).sum();
    (156..=356).contains(&apart)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4096))]

    #[test]
    fn solve_et_coagula(key in bytes(100), intent in bytes(100), nonce: Nonce, message in bytes(300)) {
        let ciphertext = encipher(&key, &intent, &nonce, &message);
        prop_assert_eq!(ciphertext.len(), message.len());
        prop_assert_eq!(decipher(&key, &intent, &nonce, &ciphertext), message);
    }

    #[test]
    fn a_message_in_pieces_is_the_same_message(message in bytes(300), a in 0..300usize, b in 0..300usize) {
        let (a, b) = (a.min(message.len()), b.min(message.len()));
        let (a, b) = (a.min(b), a.max(b));
        let whole = encipher(b"key", b"intent", &[1; NONCE_LEN], &message);
        let mut opus = MagnumOpus::new(b"key", b"intent", &[1; NONCE_LEN]);
        let pieces = [&message[..a], &message[a..b], &message[b..]].map(|piece| opus.encipher(piece));
        prop_assert_eq!(pieces.concat(), whole);
        prop_assert_eq!(opus.bytes_produced(), message.len() as u64);
    }

    /// One bit of the key, the intent or the nonce gives an unrelated keystream.
    #[test]
    fn every_input_bit_counts(
        key in prop::collection::vec(any::<u8>(), 1..100),
        intent in prop::collection::vec(any::<u8>(), 1..100),
        nonce: Nonce,
        bit: prop::sample::Index,
    ) {
        let keystream = |k: &[u8], i: &[u8], n: &Nonce| encipher(k, i, n, &[0; 64]);
        let base = keystream(&key, &intent, &nonce);
        let (mut other_key, mut other_intent, mut other_nonce) = (key.clone(), intent.clone(), nonce);
        flip(&mut other_key, bit);
        flip(&mut other_intent, bit);
        flip(&mut other_nonce, bit);
        prop_assert!(unrelated(&base, &keystream(&other_key, &intent, &nonce)));
        prop_assert!(unrelated(&base, &keystream(&key, &other_intent, &nonce)));
        prop_assert!(unrelated(&base, &keystream(&key, &intent, &other_nonce)));
    }

    /// Every firing gives a new block: no two of the first ten look alike.
    #[test]
    fn the_keystream_does_not_repeat(key in bytes(50), intent in bytes(50), nonce: Nonce) {
        let keystream = encipher(&key, &intent, &nonce, &[0; 640]);
        let blocks: Vec<&[u8]> = keystream.chunks(64).collect();
        for i in 0..blocks.len() {
            for j in 0..i {
                prop_assert!(unrelated(blocks[i], blocks[j]), "blocks {} and {}", j, i);
            }
        }
    }

    /// Key "ab" with intent "c" is not key "a" with intent "bc".
    #[test]
    fn key_and_intent_do_not_run_together(
        joined in prop::collection::vec(any::<u8>(), 1..100),
        a: prop::sample::Index,
        b: prop::sample::Index,
    ) {
        let (a, b) = (a.index(joined.len() + 1), b.index(joined.len() + 1));
        prop_assume!(a != b);
        let at = |cut: usize| encipher(&joined[..cut], &joined[cut..], &[0; NONCE_LEN], &[0; 64]);
        prop_assert!(unrelated(&at(a), &at(b)));
    }

    #[test]
    fn a_sealed_message_opens(key in bytes(100), intent in bytes(100), nonce: Nonce, message in bytes(300)) {
        let sealed = seal(&key, &intent, &nonce, &message);
        prop_assert_eq!(sealed.len(), message.len() + TAG_LEN);
        prop_assert_eq!(open(&key, &intent, &nonce, &sealed), Some(message));
    }

    /// Change one bit of anything, or the length, and nothing opens.
    #[test]
    fn a_changed_message_does_not_open(
        key in prop::collection::vec(any::<u8>(), 1..50),
        intent in prop::collection::vec(any::<u8>(), 1..50),
        nonce: Nonce,
        message in bytes(200),
        bit: prop::sample::Index,
        cut: prop::sample::Index,
        extra: u8,
    ) {
        let sealed = seal(&key, &intent, &nonce, &message);
        let (mut k, mut i, mut n, mut s) = (key.clone(), intent.clone(), nonce, sealed.clone());
        flip(&mut k, bit);
        flip(&mut i, bit);
        flip(&mut n, bit);
        flip(&mut s, bit);
        prop_assert_eq!(open(&k, &intent, &nonce, &sealed), None);
        prop_assert_eq!(open(&key, &i, &nonce, &sealed), None);
        prop_assert_eq!(open(&key, &intent, &n, &sealed), None);
        prop_assert_eq!(open(&key, &intent, &nonce, &s), None);
        prop_assert_eq!(open(&key, &intent, &nonce, &sealed[..cut.index(sealed.len())]), None);
        prop_assert_eq!(open(&key, &intent, &nonce, &[&sealed[..], &[extra]].concat()), None);
    }

    /// Not promised: `encipher` alone does not notice changes. A flipped bit of the
    /// ciphertext is the same flipped bit of the message.
    #[test]
    fn without_the_tag_changes_go_unnoticed(
        message in prop::collection::vec(any::<u8>(), 1..200),
        bit: prop::sample::Index,
    ) {
        let mut ciphertext = encipher(b"key", b"intent", &[2; NONCE_LEN], &message);
        flip(&mut ciphertext, bit);
        let mut expected = message.clone();
        flip(&mut expected, bit);
        prop_assert_eq!(decipher(b"key", b"intent", &[2; NONCE_LEN], &ciphertext), expected);
    }

    /// Not promised: a nonce used twice gives away the XOR of the two messages.
    #[test]
    fn a_repeated_nonce_leaks(a: [u8; 80], b: [u8; 80], nonce: Nonce) {
        let xor = |x: &[u8], y: &[u8]| -> Vec<u8> { x.iter().zip(y).map(|(x, y)| x ^ y).collect() };
        let (ca, cb) = (encipher(b"key", b"intent", &nonce, &a), encipher(b"key", b"intent", &nonce, &b));
        prop_assert_eq!(xor(&ca, &cb), xor(&a, &b));
    }
}

#[test]
fn printing_a_cipher_does_not_print_its_state() {
    let mut opus = MagnumOpus::new(b"key", b"intent", &[0; NONCE_LEN]);
    opus.encipher(b"four");
    assert_eq!(format!("{opus:?}"), "MagnumOpus { bytes_produced: 4, .. }");
}
