//! # Hosted::Watch::Tick_Outcome: what one timer tick did
//!
//! ## Contract
//!
//! - `Ready { Events }`: aged events in ascending path order.
//! - `Pending`: the generation matched but nothing is aged yet.
//! - `Stale`: the generation did not match; pending work is unchanged.
//! - `Closed`: the session was disposed.
//!
//! ## Limits
//!
//! - Mirrors `Hosted::Debounce::Tick_Outcome::Tick_Outcome` with `Event` values.

use super::Event::Event;

/// What one `Session::Tick` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tick_Outcome {
	/// Aged events ready for delivery.
	Ready {
		/// The ready events in ascending path order.
		Events: Vec<Event>,
	},

	/// Nothing aged yet; re-arm from `Arm_After`.
	Pending,

	/// A stale generation was rejected.
	Stale,

	/// The session was disposed.
	Closed,
}
