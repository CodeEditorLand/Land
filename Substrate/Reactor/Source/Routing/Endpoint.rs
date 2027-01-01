//! # Reactor::Routing::Endpoint: one contract with ordered candidate routes

use super::{Candidate, Contract, Fidelity};

/// A named operation endpoint and the routes that can serve it.
#[derive(Clone, Debug)]
pub struct Endpoint {
	/// Canonical method, wire or event name.
	pub name: &'static str,

	/// Owning domain, namespace or generated source label.
	pub owner: &'static str,

	/// Observable behaviour that must be preserved.
	pub contract: Contract,

	/// Minimum fidelity this particular endpoint requires.
	pub required: Fidelity,

	/// Candidate routes in priority order.
	pub candidates: Vec<Candidate>,
}

impl Endpoint {
	/// Build an endpoint with the default `Equivalent` parity requirement.
	pub fn new(
		name: &'static str,

		owner: &'static str,

		contract: Contract,

		candidates: Vec<Candidate>,
	) -> Self {
		Self {
			name,

			owner,

			contract,

			required: Fidelity::Equivalent,

			candidates,
		}
	}

	/// Override the minimum fidelity this endpoint requires.
	pub const fn requiring(mut self, required: Fidelity) -> Self {
		self.required = required;

		self
	}
}
