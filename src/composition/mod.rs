// ============================================================================
// COMPOSITION — The Great Work
//
// Two artifacts fired in the same furnace (src/athanor.rs): a hash and a cipher.
// ============================================================================

pub mod hermetic_hash;
pub mod magnum_opus;

/// Format bytes as hex.
pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Parse hex. `None` if the length is odd or a character is not a hex digit.
pub fn from_hex(hex: &str) -> Option<Vec<u8>> {
    let digits: Option<Vec<u8>> = hex.chars().map(|c| Some(c.to_digit(16)? as u8)).collect();
    let digits = digits?;
    (digits.len() % 2 == 0).then(|| digits.chunks(2).map(|d| d[0] << 4 | d[1]).collect())
}
