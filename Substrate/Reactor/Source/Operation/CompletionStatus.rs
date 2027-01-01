//! # Reactor::Operation::CompletionStatus: delivered or stale settlement
//!
//! ## Contract
//!
//! - `Delivered` MUST mean the key was live: the slot was claimed, the caller
//!   was replied to, the counters advanced and the completion was routed to the
//!   proactor.
//! - `Stale` MUST mean the key was already settled, cancelled or reused:
//!   nothing was replied, routed or aliased.
//!
//! ## Limits
//!
//! - A status only; `stale_completions` counts the late results that were
//!   rejected.

/// Whether a completion was delivered or rejected as stale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionStatus {

	/// The key was live and its settlement was delivered.
	Delivered,

	/// The key was stale and its settlement was ignored.
	Stale,
}

impl CompletionStatus {

	/// Whether the settlement was delivered.
	pub fn is_delivered(self) -> bool { matches!(self, Self::Delivered) }
}
