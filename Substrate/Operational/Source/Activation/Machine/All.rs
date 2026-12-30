//! # Operational::Activation::Machine::All: every machine
//!
//! ## Contract
//!
//! - `All() -> [Self; 4]` MUST return every machine.
//!
//! ## Limits
//!
//! - Four machines only.

impl super::Enum {

	/// Every machine.
	pub fn All() -> [Self; 4] {
		[Self::Build, Self::Runtime, Self::Dev, Self::Recovery]
	}
}
