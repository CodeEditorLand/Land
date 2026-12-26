//! # Reactor::ByteRing::Is_Empty: report whether no bytes are retained
//!
//! ## Contract
//!
//! - `is_empty() -> bool` MUST be true exactly when `len() == 0`.
//!
//! ## Limits
//!
//! - A zero-capacity ring is always empty.

impl super::ByteRing {

	/// Report whether the ring retains no bytes.
	pub fn is_empty(&self) -> bool { self.bytes.is_empty() }
}
