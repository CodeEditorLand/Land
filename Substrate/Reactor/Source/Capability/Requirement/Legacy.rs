//! # Reactor::Capability::Requirement::Legacy: requirement that falls back to the caller's path
//!
//! ## Contract
//!
//! - `Legacy(capability)` MUST build a requirement with `Fallback::Legacy`.
//!
//! ## Limits
//!
//! - Declares the policy only; the caller's legacy path must already exist.

impl super::Requirement {
	/// Build a requirement that falls back to the caller's legacy path.
	pub const fn Legacy(capability: super::super::Capability) -> Self {
		Self { capability, fallback: super::super::Fallback::Legacy }
	}
}
