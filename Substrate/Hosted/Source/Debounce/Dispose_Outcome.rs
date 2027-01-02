//! # Hosted::Debounce::Dispose_Outcome::Dispose_Outcome: what one dispose call did
//!
//! ## Contract
//!
//! - `Disposed { Discarded }`: the coalescer transitioned to closed, advanced
//!   the generation and cleared `Discarded` pending entries.
//! - `Already_Closed`: a repeated dispose changed nothing.
//!
//! ## Limits
//!
//! - Disposal is permanent; a new coalescer is required for new work.

/// Result of one `Coalescer::Dispose`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dispose_Outcome {
	/// Closed for the first time, discarding this many pending entries.
	Disposed {
		/// Number of pending entries cleared.
		Discarded: usize,
	},

	/// The coalescer was already closed.
	Already_Closed,
}
