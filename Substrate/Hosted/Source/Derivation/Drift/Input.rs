//! # Hosted::Derivation::Drift::Input: declared input row verification
//!
//! ## Contract
//!
//! - `Digest_Row::Fn(Root, Row) -> Result<Option<(String, u64)>, String>`:
//!   recompute one declared digest row through `Hosted::Digest::Tree`;
//!   `Ok(None)` when absent, `Err(message)` when unreadable.
//! - `Verify_Inputs::Fn` and `Verify_Inputs_With::Fn`: re-digest declared
//!   input rows in parallel and report `MissingInput`, `StaleInput` and
//!   `ExtraInput` findings sorted and deduplicated; the resolver variant lets
//!   generators own non-canonical digest conventions.
//!
//! ## Limits
//!
//! - Read-only; `Symbolic` rows are never compared and never read the store.

pub mod Digest_Row;

pub mod Verify_Inputs;

pub mod Verify_Inputs_With;
