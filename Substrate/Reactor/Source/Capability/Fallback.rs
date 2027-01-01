//! # Reactor::Capability::Fallback: declared policy for a missing capability
//!
//! ## Contract
//!
//! - `Legacy`: the caller's existing (legacy) path can handle the operation
//!   unchanged.
//! - `Degraded`: an explicit alternative implementation handles the operation.
//! - `Unavailable`: the operation MUST return a structured unavailable result.
//!
//! ## Limits
//!
//! - A fallback declares intent only; it does not provide an implementation.
//!   The consumer decides how to execute `Legacy` or `Degraded`, and must
//!   report `Unavailable` rather than guessing.

/// What a consumer does when a required capability is not available.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fallback {

	/// Fall back to the caller's existing path, which handles the operation.
	Legacy,

	/// Use an explicit alternative (degraded) implementation.
	Degraded,

	/// Return a structured unavailable result.
	Unavailable,
}
