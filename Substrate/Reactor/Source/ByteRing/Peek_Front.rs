//! # Reactor::ByteRing::Peek_Front: borrow the oldest retained byte
//!
//! ## Contract
//!
//! - `peek_front() -> Option<&u8>` MUST return the oldest retained byte without
//!   removing it, or `None` when empty.
//!
//! ## Limits
//!
//! - Borrows the ring; does not change `len` or `dropped_bytes`.

impl super::ByteRing {

	/// Borrow the oldest retained byte without removing it.
	pub fn peek_front(&self) -> Option<&u8> { self.bytes.front() }
}
