//! # Reactor::Scratch::Allocated_Bytes: report used arena bytes
//!
//! ## Contract
//!
//! - `allocated_bytes() -> usize` MUST report the number of bytes requested
//!   from the arena since construction or the last `reset`.
//!
//! ## Limits
//!
//! - Reports requested payload bytes, not bumpalo's alignment padding or its
//!   reserved chunk capacity.

impl super::Scratch {

	/// Return the number of bytes currently allocated from the arena.
	pub fn allocated_bytes(&self) -> usize { self.used }
}
