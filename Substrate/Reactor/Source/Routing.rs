//! # Reactor::Routing: semantic route selection, health and parity observations
//!
//! ## Contract
//!
//! - `Fidelity` MUST order route guarantees from `Incompatible` through
//!   `Unverified`, `Degraded`, `Equivalent` and `Exact`; a route satisfies a
//!   requirement only when its fidelity is at least that requirement.
//! - `Plan::resolve` MUST pick the first declared candidate that is available,
//!   meets the endpoint and policy fidelity, and whose contract permits its
//!   effect. A `Request` MUST never select `DiscardAck`; discard is permitted
//!   only for `Notification` or `Event` endpoints when the policy allows it.
//! - A missing endpoint or an exhausted candidate list MUST return a structured
//!   `Decision` gap, never panic and never silently choose an unavailable or
//!   semantically incompatible route.
//! - A candidate declared `Fidelity::Incompatible` MUST NEVER be selected, even
//!   when an endpoint or custom policy asks for `Incompatible`: it is counted
//!   as a gap, and `PlanReport::gap_endpoints` lists every gap endpoint.
//! - `Router` MUST skip candidates whose circuit is open after repeated
//!   failures, record outcomes in a bounded `Ledger`, and never grow health or
//!   ledger memory with unique endpoint names.
//! - `ObservationReport` MUST count delivered, degraded, failed and gap
//!   observations and retain at most the ledger capacity's newest endpoints.
//!
//! ## Limits
//!
//! - Fidelity is declared evidence, not a proof of behavioural equivalence;
//!   callers supply it from descriptors or verification results.
//! - Circuit opening affects later selections only. This layer never retries a
//!   failed operation, because retry safety depends on the operation contract.
//! - Health and ledgers are in-process and non-durable; time is caller-driven.

#[path = "Routing/Fidelity.rs"]
mod Fidelity_Impl;

pub use Fidelity_Impl::Fidelity;

#[path = "Routing/Kind.rs"]
mod Kind_Impl;

pub use Kind_Impl::Kind;

#[path = "Routing/Contract.rs"]
mod Contract_Impl;

pub use Contract_Impl::Contract;

#[path = "Routing/Route.rs"]
mod Route_Impl;

pub use Route_Impl::Route;

#[path = "Routing/Candidate.rs"]
mod Candidate_Impl;

pub use Candidate_Impl::Candidate;

#[path = "Routing/Endpoint.rs"]
mod Endpoint_Impl;

pub use Endpoint_Impl::Endpoint;

#[path = "Routing/Policy.rs"]
mod Policy_Impl;

pub use Policy_Impl::Policy;

#[path = "Routing/Decision.rs"]
mod Decision_Impl;

pub use Decision_Impl::Decision;

#[path = "Routing/Plan.rs"]
mod Plan_Impl;

pub use Plan_Impl::Plan;

#[path = "Routing/PlanReport.rs"]
mod PlanReport_Impl;

pub use PlanReport_Impl::PlanReport;

#[path = "Routing/ResultKind.rs"]
mod ResultKind_Impl;

pub use ResultKind_Impl::ResultKind;

#[path = "Routing/Observation.rs"]
mod Observation_Impl;

pub use Observation_Impl::Observation;

#[path = "Routing/EndpointStats.rs"]
mod EndpointStats_Impl;

pub use EndpointStats_Impl::EndpointStats;

#[path = "Routing/ObservationReport.rs"]
mod ObservationReport_Impl;

pub use ObservationReport_Impl::ObservationReport;

#[path = "Routing/Ledger.rs"]
mod Ledger_Impl;

pub use Ledger_Impl::Ledger;

#[path = "Routing/Health.rs"]
mod Health_Impl;

pub use Health_Impl::Health;

#[path = "Routing/Router.rs"]
mod Router_Impl;

pub use Router_Impl::Router;

// Carrier subject Kind for one routing plan report row.
Carrier::Define_Container_Kind!(
	PlanReportKind,
	"RoutingPlanReport",
	PlanReport
);

/// Canonical Container row carrying one routing plan report row as its Body.
pub type PlanReportContainer = Carrier::Container<PlanReportKind>;

/// Canonical Item-role alias for one routing plan report row Container row.
pub type PlanReportNotice = Carrier::Notice<PlanReportKind>;

impl PlanReport {
	/// Wraps one routing plan report row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> PlanReportContainer {
		PlanReportContainer::From_Body(NoticeID.into(), self.clone())
	}
}

// Carrier subject Kind for one routing observation row.
Carrier::Define_Container_Kind!(
	ObservationKind,
	"RoutingObservation",
	Observation
);

/// Canonical Container row carrying one routing observation row as its Body.
pub type ObservationContainer = Carrier::Container<ObservationKind>;

/// Canonical Item-role alias for one routing observation row Container row.
pub type ObservationNotice = Carrier::Notice<ObservationKind>;

impl Observation {
	/// Wraps one routing observation row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> ObservationContainer {
		ObservationContainer::From_Body(NoticeID.into(), self.clone())
	}
}

// Carrier subject Kind for one routing observation report row.
Carrier::Define_Container_Kind!(
	ObservationReportKind,
	"RoutingObservationReport",
	ObservationReport
);

/// Canonical Container row carrying one routing observation report row as its
/// Body.
pub type ObservationReportContainer = Carrier::Container<ObservationReportKind>;

/// Canonical Item-role alias for one routing observation report row Container
/// row.
pub type ObservationReportNotice = Carrier::Notice<ObservationReportKind>;

impl ObservationReport {
	/// Wraps one routing observation report row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> ObservationReportContainer {
		ObservationReportContainer::From_Body(NoticeID.into(), self.clone())
	}
}
