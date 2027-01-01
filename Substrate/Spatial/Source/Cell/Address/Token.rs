//! # Spatial::Cell::Address::Token: the S2 token of a cell id
//!
//! ## Contract
//!
//! - `Fn(<ID>) -> String` MUST return the S2 token: lowercase hex with trailing
//!   zeros trimmed.
//!
//! ## Limits
//!
//! - Trims trailing zeros only.

/// The S2 token of a cell id: lowercase hex with trailing zeros trimmed.
pub fn Fn(ID: u64) -> String {
	format!("{ID:016x}").trim_end_matches('0').to_string()
}
