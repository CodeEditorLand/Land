//! # Kernel::Position::New: build a position
//!
//! ## Contract
//!
//! - `Struct::New(<Index>) -> Struct`: builds a position at `Index`, keeping
//!   the index unchanged.
//!
//! ## Limits
//!
//! - No bounds check.

impl KernelPosition {
	/// Build a position at `Index`.
	pub fn New(Index: usize) -> Self { Self(Index) }
}

use super::KernelPosition;
