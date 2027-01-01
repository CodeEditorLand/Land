//! # Hosted::Remap::Refusal: a proof refusal with a repair hint
//!
//! ## Contract
//!
//! - `Reason` names the missing or failed proof rule.
//! - `Repair` names one member of the closed repair menu.
//!
//! ## Limits
//!
//! - No free-text detail and no nested cause; `RemapError::Refused` carries
//!   this value.

/// A refused structural proof.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Refusal {
	/// Why the proof was refused.
	pub Reason: RefusalReason,

	/// The repair direction.
	pub Repair: RepairHint,
}

impl Refusal {
	/// Builds one refusal.
	pub const fn New(Reason: RefusalReason, Repair: RepairHint) -> Self {
		Self { Reason, Repair }
	}
}

use super::{RefusalReason::RefusalReason, RepairHint::RepairHint};
