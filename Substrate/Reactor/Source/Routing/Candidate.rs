//! # Reactor::Routing::Candidate: one declared implementation of a surface

use super::{Fidelity, Route};
use crate::Capability::Capability;

/// One candidate route in priority order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
	/// Execution layer used by this candidate.
	pub route: Route,

	/// Stable id used for health tracking and diagnostics.
	pub implementation: &'static str,

	/// Declared semantic strength of this candidate.
	pub fidelity: Fidelity,

	/// Capability that must be available for this candidate, if any.
	pub capability: Option<Capability>,
}

impl Candidate {
	/// Build a candidate without a capability requirement.
	pub const fn new(
		route: Route,

		implementation: &'static str,

		fidelity: Fidelity,
	) -> Self {
		Self { route, implementation, fidelity, capability: None }
	}

	/// Require a runtime capability before this candidate is usable.
	pub const fn requiring(mut self, capability: Capability) -> Self {
		self.capability = Some(capability);

		self
	}
}
