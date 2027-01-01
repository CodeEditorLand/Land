//! # Reactor::ByteRing::Peek_Back: borrow the newest retained byte
//!
//! ## Contract
//!
//! - `peek_back() -> Option<&u8>` MUST return the newest retained byte without
//!   removing it, or `None` when empty.
//!
//! ## Limits
//!
//! - Borrows the ring; does not change `len` or `dropped_bytes`.

impl super::ByteRing {

	/// Borrow the newest retained byte without removing it.
	pub fn peek_back(&self) -> Option<&u8> { self.bytes.back() }
}
