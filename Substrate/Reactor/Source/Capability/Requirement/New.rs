//! # Reactor::Capability::Requirement::New: build a requirement with a fallback policy
//!
//! ## Contract
//!
//! - `new(capability, fallback)` MUST build the requirement for that pair.
//!
//! ## Limits
//!
//! - The requirement is a plain value; nothing is registered by building it.

impl super::Requirement {
	/// Build a requirement for `capability` with fallback policy `fallback`.
	pub const fn new(
		capability: super::super::Capability,

		fallback: super::super::Fallback,
	) -> Self {
		Self { capability, fallback }
	}
}
