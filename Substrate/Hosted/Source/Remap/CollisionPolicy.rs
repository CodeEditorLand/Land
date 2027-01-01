//! # Hosted::Remap::CollisionPolicy: what a many-to-one remap does
//!
//! ## Contract
//!
//! - `Reject` is the default and returns the deterministic minimum collision.
//! - `Reduce` is the only many-to-one merge policy; it requires a `Combine` and
//!   an explicit `FoldOrder`.
//! - `LastWinsSequential` is explicit compatibility only and is accepted by the
//!   sequential path alone; it must never be selected for parallel work.
//!
//! ## Limits
//!
//! - The policy does not prove a combine's marker promises; tests do.

/// What to do when two sources reach one destination.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CollisionPolicy<C> {
	/// Reject the remap with a deterministic collision.
	Reject,

	/// Combine colliding values with the supplied reducer and order.
	Reduce {
		/// The reducer.
		Combine: C,

		/// The fold order.
		Order: FoldOrder,
	},

	/// Overwrite in input order; sequential only.
	LastWinsSequential,
}

use super::FoldOrder::FoldOrder;
