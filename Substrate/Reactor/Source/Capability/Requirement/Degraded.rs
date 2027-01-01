//! # Reactor::Capability::Requirement::Degraded: requirement with a degraded alternative
//!
//! ## Contract
//!
//! - `Degraded(capability)` MUST build a requirement with `Fallback::Degraded`.
//!
//! ## Limits
//!
//! - Declares the policy only; an alternative implementation must already be
//!   compiled and wired by the consumer.

impl super::Requirement {
	/// Build a requirement that uses an explicit degraded alternative.
	pub const fn Degraded(capability: super::super::Capability) -> Self {
		Self { capability, fallback: super::super::Fallback::Degraded }
	}
}
