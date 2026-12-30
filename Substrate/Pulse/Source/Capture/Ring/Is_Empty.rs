//! # Pulse::Capture::Ring::Is_Empty: whether the ring holds no entries
//!
//! ## Contract
//!
//! - `Is_Empty() -> bool` MUST return whether the ring holds no entries.
//!
//! ## Limits
//!
//! - Tests retained entries only.

impl super::Struct {

	/// Whether the ring holds no entries.
	pub fn Is_Empty(&self) -> bool { self.Entries.is_empty() }
}
