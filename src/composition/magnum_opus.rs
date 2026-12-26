// ============================================================================
// THE MAGNUM OPUS — an intent-keyed stream cipher
//
// key + intent + nonce are fed to the athanor. What comes out is XORed with the
// message. Enciphering and deciphering are the same act: Solve et Coagula.
//
// `intent` is extra key material with a readable name. The cipher does not
// understand it. It only guarantees that a different byte string is a different
// input, whatever the lengths: every part is encoded with its length.
//
// The nonce must be different for every message under the same key and intent.
// Reuse it and the keystream repeats, and two ciphertexts XOR to the XOR of
// their plaintexts.
//
// `encipher` alone does not authenticate: flip a ciphertext bit and the same
// plaintext bit flips, silently. `seal` adds a tag over key, intent, nonce and
// ciphertext, so `open` refuses a changed message or a wrong intent.
//
// NOT cryptanalysed. Do not protect real data with it.
// ============================================================================

use crate::athanor::{Athanor, Domain, Stream};

/// Nonce length in bytes. Long enough to pick at random.
pub const NONCE_LEN: usize = 24;

/// Tag length in bytes.
pub const TAG_LEN: usize = 32;

/// The cipher as a stream: feed it a message in pieces of any size.
#[derive(Clone)]
pub struct MagnumOpus {
    stream: Stream,
    bytes_produced: u64,
}

// Written by hand so that printing a cipher never prints its secret state.
impl core::fmt::Debug for MagnumOpus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("MagnumOpus")
            .field("bytes_produced", &self.bytes_produced)
            .finish_non_exhaustive()
    }
}

impl MagnumOpus {
    pub fn new(key: &[u8], intent: &[u8], nonce: &[u8; NONCE_LEN]) -> Self {
        Self {
            stream: Athanor::of_parts(Domain::Keystream, &[key, intent, nonce]).stream(),
            bytes_produced: 0,
        }
    }

    /// Solve: XOR the message with the next bytes of the keystream.
    pub fn encipher(&mut self, plaintext: &[u8]) -> Vec<u8> {
        let mut out = plaintext.to_vec();
        self.stream.xor(&mut out);
        self.bytes_produced += out.len() as u64;
        out
    }

    /// Coagula: the same act.
    pub fn decipher(&mut self, ciphertext: &[u8]) -> Vec<u8> {
        self.encipher(ciphertext)
    }

    /// How many bytes of keystream have been used.
    pub fn bytes_produced(&self) -> u64 {
        self.bytes_produced
    }
}

/// Encipher a whole message. No authentication; see [`seal`].
pub fn encipher(key: &[u8], intent: &[u8], nonce: &[u8; NONCE_LEN], plaintext: &[u8]) -> Vec<u8> {
    MagnumOpus::new(key, intent, nonce).encipher(plaintext)
}

/// Decipher a whole message. A wrong key, intent or nonce gives garbage, not an
/// error; see [`open`].
pub fn decipher(key: &[u8], intent: &[u8], nonce: &[u8; NONCE_LEN], ciphertext: &[u8]) -> Vec<u8> {
    encipher(key, intent, nonce, ciphertext)
}

fn tag(key: &[u8], intent: &[u8], nonce: &[u8; NONCE_LEN], ciphertext: &[u8]) -> [u8; TAG_LEN] {
    Athanor::of_parts(Domain::Tag, &[key, intent, nonce, ciphertext]).stone()
}

/// Encipher and append a tag. The output is `ciphertext || tag`.
pub fn seal(key: &[u8], intent: &[u8], nonce: &[u8; NONCE_LEN], plaintext: &[u8]) -> Vec<u8> {
    let mut sealed = encipher(key, intent, nonce, plaintext);
    let tag = tag(key, intent, nonce, &sealed);
    sealed.extend_from_slice(&tag);
    sealed
}

/// Check the tag, then decipher. `None` if anything was changed or if the key,
/// intent or nonce is not the one used to seal.
pub fn open(key: &[u8], intent: &[u8], nonce: &[u8; NONCE_LEN], sealed: &[u8]) -> Option<Vec<u8>> {
    let (ciphertext, found) = sealed.split_at(sealed.len().checked_sub(TAG_LEN)?);
    let expected = tag(key, intent, nonce, ciphertext);
    // Look at every byte before deciding, so timing does not say where it differs.
    let difference = expected.iter().zip(found).fold(0, |d, (a, b)| d | (a ^ b));
    (difference == 0).then(|| decipher(key, intent, nonce, ciphertext))
}
