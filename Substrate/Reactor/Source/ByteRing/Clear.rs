//! # Reactor::ByteRing::Clear: empty the byte ring
//!
//! ## Contract
//!
//! - `clear()` MUST remove every retained byte and leave `len() == 0`.
//!
//! ## Limits
//!
//! - `dropped_bytes` is cumulative and is not reset by `clear`.

impl super::ByteRing {

	/// Remove every retained byte.
	pub fn clear(&mut self) { self.bytes.clear(); }
}
