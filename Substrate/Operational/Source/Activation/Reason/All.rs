//! # Operational::Activation::Reason::All: every reason
//!
//! ## Contract
//!
//! - `Fn() -> [ActivationReason; ActivationReason::ALL.len()]` MUST return every
//!   reason.
//!
//! ## Limits
//!
//! - Six reasons only.

/// Every reason.
pub fn Fn() -> [Reason; Reason::ALL.len()] {
	Reason::ALL.try_into().unwrap()
}

use super::ActivationReason as Reason;
