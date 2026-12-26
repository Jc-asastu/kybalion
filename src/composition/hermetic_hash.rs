// ============================================================================
// THE HERMETIC HASH — seven stages, 256 bits
//
// Calcination -> Dissolution -> Separation -> Conjunction -> Fermentation
//             -> Distillation -> Coagulation
//
// The stages live in src/athanor.rs. This file feeds them a message.
//
// Integers only. The first version used f64, sin and cos, and gave a different
// digest for every one of 2000 inputs under a second math library.
//
// NOT cryptanalysed. Do not use it where a real hash is needed.
// ============================================================================

use crate::athanor::{Athanor, Domain};

/// Hash `input` to 256 bits.
pub fn hermetic_hash(input: &[u8]) -> [u8; 32] {
    let mut furnace = Athanor::new(Domain::Hash);
    furnace.calcinate(input);
    furnace.stone()
}

/// How many bits differ between two digests.
pub fn bits_changed(a: &[u8; 32], b: &[u8; 32]) -> u32 {
    a.iter().zip(b).map(|(x, y)| (x ^ y).count_ones()).sum()
}
