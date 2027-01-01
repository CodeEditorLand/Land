//! # Reactor::Capability::Requirement::Unavailable: requirement that answers structured unavailable
//!
//! ## Contract
//!
//! - `Unavailable(capability)` MUST build a requirement with
//!   `Fallback::Unavailable`.
//!
//! ## Limits
//!
//! - Declares the policy only; the consumer formats the unavailable response.

impl super::Requirement {
	/// Build a requirement that answers with a structured unavailable result.
	pub const fn Unavailable(capability: super::super::Capability) -> Self {
		Self { capability, fallback: super::super::Fallback::Unavailable }
	}
}
