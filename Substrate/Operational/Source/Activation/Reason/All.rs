//! # Operational::Activation::Reason::All: every reason
//!
//! ## Contract
//!
//! - `Fn() -> [ActivationReason; 6]` MUST return every reason.
//!
//! ## Limits
//!
//! - Six reasons only.

/// Every reason.
pub fn Fn() -> [super::ActivationReason; 6] {

	[
		super::ActivationReason::Requested,

		super::ActivationReason::Cued,

		super::ActivationReason::Allowed,

		super::ActivationReason::Blocked,

		super::ActivationReason::Excluded,

		super::ActivationReason::Reused,
	]
}
