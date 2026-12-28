//! # Reactor::Routing::Observation: one recorded routing outcome

use super::{Fidelity, ResultKind, Route};

/// One runtime outcome for a surface and route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {

	/// Surface name; dynamic unknown names are allowed.
	pub surface:String,

	/// Route that ran, or `Unavailable` for a gap.
	pub route:Route,

	/// Implementation id that ran, or `""` for a gap/discard.
	pub implementation:&'static str,

	/// Declared fidelity of the route.
	pub fidelity:Fidelity,

	/// Outcome category.
	pub result:ResultKind,
}

impl Observation {

	/// Build an observation from a routing decision and an outcome.
	pub fn new(
		surface:impl Into<String>,

		route:Route,

		implementation:&'static str,

		fidelity:Fidelity,

		result:ResultKind,
	) -> Self {
		Self { surface:surface.into(), route, implementation, fidelity, result }
	}
}
