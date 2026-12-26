// ============================================================================
// HERMETIC COMPUTING FRAMEWORK
//
// "The lips of wisdom are closed, except to the ears of Understanding."
//
// The Seven Hermetic Principles, read as Rust traits. Each trait states the laws
// it must obey, and tests/laws.rs tries to break them on thousands of random
// cases. Where a correspondence carries no law, the docs call it a metaphor.
//
// A research artifact, not production cryptography.
// ============================================================================

pub mod athanor;
pub mod composition;
pub mod principles;

#[cfg(feature = "wasm")]
pub mod wasm;
