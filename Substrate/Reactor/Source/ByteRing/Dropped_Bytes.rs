//! # Reactor::ByteRing::Dropped_Bytes: count dropped bytes
//!
//! ## Contract
//!
//! - `dropped_bytes() -> u64` MUST return the cumulative number of bytes
//!   dropped from the front for lack of capacity.
//!
//! ## Limits
//!
//! - Cumulative across the ring's lifetime; `clear` does not reset it.

impl super::ByteRing {

	/// Return the cumulative number of dropped bytes.
	pub fn dropped_bytes(&self) -> u64 { self.dropped }
}
