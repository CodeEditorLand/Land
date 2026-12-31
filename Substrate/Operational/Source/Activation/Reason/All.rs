//! # Operational::Activation::Reason::All: every reason
//!
//! ## Contract
//!
//! - `All() -> [Self; 6]` MUST return every reason.
//!
//! ## Limits
//!
//! - Six reasons only.

impl super::ActivationReason {
	/// Every reason.
	pub fn All() -> [Self; 6] {
		[
			Self::Requested,
			Self::Cued,
			Self::Allowed,
			Self::Blocked,
			Self::Excluded,
			Self::Reused,
		]
	}
}
