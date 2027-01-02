//! # Hosted::Watch::Submit_Outcome: what one event submission did
//!
//! ## Contract
//!
//! - `Accepted`: new pending path.
//! - `Coalesced`: pending path whose kind and deadline were replaced.
//! - `Ignored`: the shared skip predicate dropped the event before the
//!   coalescer.
//! - `Full`: capacity reached; drop-newest backpressure.
//! - `Closed`: the session was disposed.
//!
//! ## Limits
//!
//! - Mirrors `Hosted::Debounce::Submit_Outcome::Submit_Outcome` plus `Ignored`.

/// What one `Session::Submit` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Submit_Outcome {
	/// A new pending path was admitted.
	Accepted,

	/// An already pending path was replaced.
	Coalesced,

	/// The shared skip predicate ignored the path.
	Ignored,

	/// The pending map was at capacity; the newest path was dropped.
	Full,

	/// The session was disposed.
	Closed,
}
