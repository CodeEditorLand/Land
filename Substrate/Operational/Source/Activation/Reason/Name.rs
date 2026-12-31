//! # Operational::Activation::Reason::Name: the reason's lowercase name
//!
//! ## Contract
//!
//! - `Name(&self) -> &'static str` MUST return the declared lowercase name.
//!
//! ## Limits
//!
//! - One literal per variant.

impl super::ActivationReason {
	/// The variant's declared literal.
	pub fn Name(&self) -> &'static str {
		match self {
			Self::Requested => "requested",

			Self::Cued => "cued",

			Self::Allowed => "allowed",

			Self::Blocked => "blocked",

			Self::Excluded => "excluded",

			Self::Reused => "reused",
		}
	}
}
