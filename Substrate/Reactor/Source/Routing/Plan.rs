//! # Reactor::Routing::Plan: deterministic endpoint table and resolution
//!
//! ## Contract
//!
//! - `new(endpoints)` MUST sort endpoints by name and keep the first declared
//!   endpoint for a duplicate name.
//! - `resolve(name, available, policy)` MUST pick the first declared candidate
//!   that is not `Unavailable`, is not `Incompatible`, meets the higher of the
//!   endpoint requirement and policy minimum, is allowed to discard under the
//!   contract and policy, and whose required capability is available.
//! - A missing endpoint or an exhausted candidate list MUST return a structured
//!   `Decision` gap (`UnlistedEndpoint`, `NoAvailableCompatibleImplementation`,
//!   `DiscardNotAllowedForShape` or `NoSemanticallyCompatibleRoute`).
//! - `report` MUST count every endpoint exactly once and list every gap
//!   endpoint name in ascending order.
//!
//! ## Limits
//!
//! - An `Incompatible` candidate is never selected, even when an endpoint or a
//!   custom policy asks for `Fidelity::Incompatible`: incompatibility means the
//!   route cannot preserve the contract.
//! - Resolution is a pure decision over declared metadata; it never runs or
//!   probes a candidate.

use super::{Decision, Endpoint, Fidelity, PlanReport, Policy, Route};
use crate::Capability::CapabilitySet;

/// An immutable endpoint catalog sorted by name.
#[derive(Clone, Debug, Default)]
pub struct Plan {
	/// Endpoints sorted ascending by name, first declaration wins duplicates.
	endpoints: Vec<Endpoint>,
}

impl Plan {
	/// Build a plan from endpoints, sorting by name and keeping the first of
	/// duplicate names.
	pub fn new(mut endpoints: Vec<Endpoint>) -> Self {
		endpoints.sort_by(|left, right| left.name.cmp(right.name));

		endpoints.dedup_by(|later, earlier| later.name == earlier.name);

		Self { endpoints }
	}

	/// All endpoints in ascending name order.
	pub fn endpoints(&self) -> &[Endpoint] { &self.endpoints }

	/// Number of endpoints in the plan.
	pub fn len(&self) -> usize { self.endpoints.len() }

	/// Whether the plan has no endpoints.
	pub fn is_empty(&self) -> bool { self.endpoints.is_empty() }

	/// Look up one endpoint by exact name.
	pub fn find(&self, name: &str) -> Option<&Endpoint> {
		self.endpoints
			.binary_search_by(|endpoint| endpoint.name.cmp(name))
			.ok()
			.map(|index| &self.endpoints[index])
	}

	/// Resolve `name` against available capabilities and a routing policy.
	pub fn resolve(
		&self,

		name: &str,

		available: &CapabilitySet,

		policy: &Policy,
	) -> Decision {
		let Some(endpoint) = self.find(name) else {
			return Decision::Gap("UnlistedEndpoint");
		};

		let required = if endpoint.required.rank() >= policy.minimum.rank() {
			endpoint.required
		} else {
			policy.minimum
		};

		let mut saw_compatible = false;

		let mut saw_discard_blocked = false;

		for candidate in &endpoint.candidates {
			if candidate.route.is_unavailable() {
				continue;
			}

			if candidate.fidelity == Fidelity::Incompatible {
				continue;
			}

			if !candidate.fidelity.satisfies(required) {
				continue;
			}

			if candidate.route.is_discard()
				&& !(endpoint.contract.kind.may_discard()
					&& policy.allow_discard)
			{
				saw_discard_blocked = true;

				continue;
			}

			saw_compatible = true;

			if let Some(capability) = candidate.capability {
				if !available.contains(capability) {
					continue;
				}
			}

			return Decision::Chosen(
				candidate.route,
				candidate.implementation,
				candidate.fidelity,
				"SelectedHighestPriorityCompatibleRoute",
			);
		}

		if saw_compatible {
			Decision::Gap("NoAvailableCompatibleImplementation")
		} else if saw_discard_blocked {
			Decision::Gap("DiscardNotAllowedForShape")
		} else {
			Decision::Gap("NoSemanticallyCompatibleRoute")
		}
	}

	/// Summarize the plan under the given availability and policy.
	pub fn report(
		&self,

		available: &CapabilitySet,

		policy: &Policy,
	) -> PlanReport {
		let mut report = PlanReport::default();

		for endpoint in &self.endpoints {
			report.total += 1;

			let decision = self.resolve(endpoint.name, available, policy);

			if decision.is_gap() {
				report.gaps += 1;

				report.gap_endpoints.push(endpoint.name);

				continue;
			}

			match decision.fidelity {
				Fidelity::Exact => report.exact += 1,

				Fidelity::Equivalent => report.equivalent += 1,

				Fidelity::Degraded => report.degraded += 1,

				Fidelity::Unverified => report.unverified += 1,

				Fidelity::Incompatible => {
					report.gaps += 1;

					report.gap_endpoints.push(endpoint.name);
				},
			}
		}

		report
	}

	/// Whether a candidate route is usable under `endpoint`, `available` and
	/// `policy`, ignoring health.
	pub(crate) fn accepts(
		endpoint: &Endpoint,

		candidate: &super::Candidate,

		available: &CapabilitySet,

		policy: &Policy,
	) -> bool {
		let required = if endpoint.required.rank() >= policy.minimum.rank() {
			endpoint.required
		} else {
			policy.minimum
		};

		if candidate.route.is_unavailable()
			|| candidate.fidelity == Fidelity::Incompatible
			|| !candidate.fidelity.satisfies(required)
		{
			return false;
		}

		if candidate.route.is_discard()
			&& !(endpoint.contract.kind.may_discard() && policy.allow_discard)
		{
			return false;
		}

		match candidate.capability {
			Some(capability) => available.contains(capability),

			None => true,
		}
	}
}

// Keep the Route import used by doc-level exhaustive checks without exposing a
// second route abstraction.
const _: Option<Route> = None;
