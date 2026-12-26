// ============================================================================
// WASM BINDINGS — what the playground in docs/ calls
//
// Build with `node playground/build.mjs`.
// ============================================================================

use crate::composition::{from_hex, hermetic_hash, magnum_opus, to_hex};
use crate::principles::correspondence::hebrew_letter_value;
use crate::principles::polarity::{Gate, Qubit, H, S, X, Z};
use wasm_bindgen::prelude::*;

/// Digest of some bytes, in hex.
#[wasm_bindgen]
pub fn hash(input: &[u8]) -> String {
    to_hex(&hermetic_hash::hermetic_hash(input))
}

fn nonce(hex: &str) -> Result<[u8; magnum_opus::NONCE_LEN], String> {
    from_hex(hex)
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(|| format!("the nonce must be {} bytes in hex", magnum_opus::NONCE_LEN))
}

/// `ciphertext || tag`, in hex.
#[wasm_bindgen]
pub fn seal(key: &[u8], intent: &[u8], nonce_hex: &str, plaintext: &[u8]) -> Result<String, String> {
    Ok(to_hex(&magnum_opus::seal(
        key,
        intent,
        &nonce(nonce_hex)?,
        plaintext,
    )))
}

/// The plaintext. Fails if the message was changed or the key, intent or nonce is
/// wrong.
#[wasm_bindgen]
pub fn open(key: &[u8], intent: &[u8], nonce_hex: &str, sealed_hex: &str) -> Result<Vec<u8>, String> {
    let sealed = from_hex(sealed_hex).ok_or("the ciphertext is not hex")?;
    magnum_opus::open(key, intent, &nonce(nonce_hex)?, &sealed).ok_or_else(|| {
        "refused: the key, the intent, the nonce or the text is not the one that was sealed".into()
    })
}

/// Decipher without checking the tag, to show what a wrong intent gives.
#[wasm_bindgen]
pub fn decipher(key: &[u8], intent: &[u8], nonce_hex: &str, ciphertext_hex: &str) -> Result<Vec<u8>, String> {
    let ciphertext = from_hex(ciphertext_hex).ok_or("the ciphertext is not hex")?;
    Ok(magnum_opus::decipher(
        key,
        intent,
        &nonce(nonce_hex)?,
        &ciphertext,
    ))
}

/// Standard value of a Hebrew letter, or 0 for anything else.
#[wasm_bindgen]
pub fn letter_value(letter: char) -> u32 {
    hebrew_letter_value(letter).unwrap_or(0) as u32
}

/// The qubit of the playground.
#[wasm_bindgen]
pub struct QubitLab(Qubit);

#[wasm_bindgen]
impl QubitLab {
    /// Prepare |0>, |1>, |+> or |->.
    #[wasm_bindgen(constructor)]
    pub fn new(name: &str) -> Result<QubitLab, String> {
        Ok(QubitLab(match name {
            "0" => Qubit::zero(),
            "1" => Qubit::one(),
            "+" => Qubit::plus(),
            "-" => Qubit::minus(),
            _ => return Err(format!("unknown state {name}")),
        }))
    }

    pub fn apply(&mut self, gate: &str) -> Result<(), String> {
        let gate: Gate = match gate {
            "H" => H,
            "X" => X,
            "Z" => Z,
            "S" => S,
            _ => return Err(format!("unknown gate {gate}")),
        };
        self.0 = self.0.apply(gate);
        Ok(())
    }

    /// Collapse. `threshold` must be a fresh random number in [0, 1).
    pub fn measure(&mut self, threshold: f64) -> bool {
        let result = self.0.measure(threshold);
        self.0 = result.collapsed;
        result.value
    }

    /// x, y, z on the Bloch sphere.
    pub fn bloch(&self) -> Vec<f64> {
        let (x, y, z) = self.0.bloch();
        vec![x, y, z]
    }

    pub fn prob_one(&self) -> f64 {
        self.0.prob_one()
    }
}
