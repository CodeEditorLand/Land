//! # Reactor::Routing::Router: health-aware resolution and observation
//!
//! ## Contract
//!
//! - `resolve` MUST apply the same candidate acceptance rules as
//!   `Plan::resolve` (availability, fidelity, discard shape, capability and
//!   never `Incompatible`), and additionally skip candidates whose
//!   implementation circuit is open.
//! - When at least one compatible candidate was skipped only because its
//!   circuit is open, `resolve` MUST return `AllCompatibleRoutesCircuitOpen`;
//!   otherwise it MUST return the same structured gap reason as
//!   `Plan::resolve`.
//! - `record` MUST always append to the bounded ledger first, and then update
//!   circuit health for non-empty implementations whose result is not `Gap`:
//!   `Delivered` and `Degraded` record a success, `Failed` records a failure.
//! - `health` MUST report a copy of the current state, `reset_health` MUST
//!   close and clear an observed circuit for a probe, and `report` MUST return
//!   a snapshot of the ledger.
//!
//! ## Limits
//!
//! - Circuit opening affects later selections only; the router never retries
//!   and never mutates its immutable plan.
//! - Health is bounded by the number of observed implementation ids, and the
//!   ledger is bounded by its construction capacity; both are in-process and
//!   non-durable, and time is caller-driven.
//! - Health is updated per implementation: concurrent `record` calls on one
//!   implementation do not lose updates, while a `resolve` may observe
//!   different implementations at different instants.

use bbtree::BBTreeMap;

use super::{
	Decision,
	Endpoint,
	Fidelity,
	Health,
	Ledger,
	Observation,
	ObservationReport,
	Plan,
	Policy,
	ResultKind,
	Route,
};
use crate::Capability::CapabilitySet;

/// A plan with failure-aware route selection and bounded observation history.
pub struct Router {
	/// Immutable endpoint catalog.
	plan: Plan,

	/// Failure threshold per implementation.
	threshold: u32,

	/// Circuit state keyed by implementation id.
	health: BBTreeMap<&'static str, Health>,

	/// Bounded runtime observation ledger.
	ledger: Ledger,
}

impl std::fmt::Debug for Router {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("Router")
			.field("threshold", &self.threshold)
			.finish_non_exhaustive()
	}
}

impl Router {
	/// Build a router with the given failure threshold and ledger capacity.
	pub fn new(plan: Plan, threshold: u32, ledger_capacity: usize) -> Self {
		Self {
			plan,

			threshold,

			health: BBTreeMap::new(),

			ledger: Ledger::new(ledger_capacity),
		}
	}

	/// The underlying endpoint plan.
	pub fn plan(&self) -> &Plan { &self.plan }

	/// The observation ledger.
	pub fn ledger(&self) -> &Ledger { &self.ledger }

	/// Resolve an endpoint while skipping implementations whose circuit is
	/// open.
	pub fn resolve(
		&self,

		name: &str,

		available: &CapabilitySet,

		policy: &Policy,
	) -> Decision {
		let Some(endpoint) = self.plan.find(name) else {
			return Decision::Gap("UnlistedEndpoint");
		};

		let mut saw_open = false;

		for candidate in &endpoint.candidates {
			if !Plan::accepts(endpoint, candidate, available, policy) {
				continue;
			}

			if self
				.health
				.read(candidate.implementation, |_, state| state.is_open())
				.unwrap_or(false)
			{
				saw_open = true;

				continue;
			}

			return Decision::Chosen(
				candidate.route,
				candidate.implementation,
				candidate.fidelity,
				"SelectedHighestPriorityHealthyRoute",
			);
		}

		if saw_open {
			Decision::Gap("AllCompatibleRoutesCircuitOpen")
		} else {
			decision_reason_without_health(endpoint, available, policy)
		}
	}

	/// Record one outcome, updating circuit health and the bounded ledger.
	pub fn record(&self, observation: &Observation) {
		self.ledger.record(observation);

		if observation.implementation.is_empty()
			|| matches!(observation.result, ResultKind::Gap)
		{
			return;
		}

		let mut Fresh = Health::new(self.threshold);

		apply_result(&mut Fresh, observation.result);

		// An allocator failure leaves health unchanged; the ledger already
		// recorded the observation.
		let _ = self.health.update_or_insert(
			observation.implementation,
			Fresh,
			|_, state, _| apply_result(state, observation.result),
		);
	}

	/// Current health of one implementation, if it has been observed.
	pub fn health(&self, implementation: &str) -> Option<Health> {
		self.health.get_copied(implementation)
	}

	/// Close an open circuit and clear its consecutive failures for a probe.
	pub fn reset_health(&self, implementation: &str) {
		let _ = self.health.update(implementation, |_, state| state.reset());
	}

	/// Snapshot the bounded observation ledger.
	pub fn report(&self) -> ObservationReport { self.ledger.report() }
}

/// Apply one observation's outcome to a circuit health state.
fn apply_result(state: &mut Health, result: ResultKind) {
	match result {
		ResultKind::Delivered | ResultKind::Degraded => state.record_success(),

		ResultKind::Failed => state.record_failure(),

		ResultKind::Gap => {},
	}
}

/// Produce the same structured gap reason as `Plan::resolve` when health is
/// not the limiting factor.
fn decision_reason_without_health(
	endpoint: &Endpoint,

	available: &CapabilitySet,

	policy: &Policy,
) -> Decision {
	let required = if endpoint.required.rank() >= policy.minimum.rank() {
		endpoint.required
	} else {
		policy.minimum
	};

	let mut saw_compatible = false;

	let mut saw_discard_blocked = false;

	for candidate in &endpoint.candidates {
		if candidate.route == Route::Unavailable
			|| candidate.fidelity == Fidelity::Incompatible
			|| !candidate.fidelity.satisfies(required)
		{
			continue;
		}

		if candidate.route.is_discard()
			&& !(endpoint.contract.kind.may_discard() && policy.allow_discard)
		{
			saw_discard_blocked = true;

			continue;
		}

		saw_compatible = true;
	}

	if saw_compatible {
		Decision::Gap("NoAvailableCompatibleImplementation")
	} else if saw_discard_blocked {
		Decision::Gap("DiscardNotAllowedForShape")
	} else {
		Decision::Gap("NoSemanticallyCompatibleRoute")
	}
}
