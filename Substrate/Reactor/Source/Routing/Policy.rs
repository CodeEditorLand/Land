//! # Reactor::Routing::Policy: caller-selected strictness and discard rules

use super::Fidelity;

/// Routing policy applied to every candidate of a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
	/// Minimum fidelity a candidate must declare.
	pub minimum: Fidelity,

	/// Whether notifications and events may use `DiscardAck`.
	pub allow_discard: bool,
}

impl Default for Policy {
	fn default() -> Self { Self::Parity() }
}

impl Policy {
	/// Strict 1:1 parity: only exact or equivalent routes, no discards.
	pub const fn Parity() -> Self {
		Self { minimum: Fidelity::Equivalent, allow_discard: false }
	}

	/// Compatibility mode: unverified legacy routes are usable, but only
	/// notifications and events may be discarded.
	pub const fn Compatible() -> Self {
		Self { minimum: Fidelity::Unverified, allow_discard: true }
	}

	/// Diagnostic mode: include degraded routes for planned surfaces.
	pub const fn Diagnostic() -> Self {
		Self { minimum: Fidelity::Degraded, allow_discard: false }
	}
}
