//! # Hosted::Debounce::Submit_Outcome::Submit_Outcome: what one submission did
//!
//! ## Contract
//!
//! - `Accepted`: the key was not pending and a new entry was inserted.
//! - `Coalesced`: the key was already pending and its value and deadline were
//!   replaced.
//! - `Full`: the key was not pending and the pending map was at capacity; the
//!   submission was dropped without changing any entry.
//! - `Closed`: the coalescer has been disposed; the submission was dropped.
//!
//! ## Limits
//!
//! - The outcome carries no key, deadline or generation: owners re-arm from
//!   `Arm_After()` after any accepted or coalesced submission.

/// Result of one `Coalescer::Submit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Submit_Outcome {
	/// A new key was admitted.
	Accepted,

	/// An existing pending key was replaced.
	Coalesced,

	/// Refused because the pending map was at capacity.
	Full,

	/// Refused because the coalescer was disposed.
	Closed,
}
