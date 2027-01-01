//! # Reactor::Conformance: behavioural conformance suites and parity certificates
//!
//! ## Contract
//!
//! - A `Verdict` is one of `Passed`, `Failed(detail)`, `Unsupported(detail)` or
//!   `Gap(detail)`; only `Passed` counts as evidence.
//! - A `Check` compares one named case of one `endpoint` in one `family`.
//!   `endpoint` is the canonical `Routing::Endpoint::name` (or a descriptor
//!   identity when the check covers a schema descriptor), never a free-form
//!   surface label; `Certificate::endpoint` and
//!   `Report::fidelity_for(endpoint)` use the same identity. `Suite::is_exact`
//!   is true only when the suite has at least one check and every check passed.
//! - A `Suite` is behavioural by default; `.structural()` marks routing, schema
//!   or coverage invariants. Structural checks prove structure and MUST NOT
//!   certify `Exact` fidelity.
//! - A `Certificate` aggregates checks per `(endpoint, family)`, matching both
//!   ASCII case-insensitively so spellings that differ only in letter case
//!   certify one canonical group and every distinct route stays counted. It is
//!   exact only when it has at least one check, every check passed, and at
//!   least one contributing suite is behavioural; its `fidelity()` is `Exact`
//!   only then and `Unverified` otherwise. `Equivalent` is never granted
//!   without proof.
//! - `Report::certificates` aggregates across every suite, sorts by `endpoint`
//!   then `family`, and is deterministic for the same suites.
//! - `Report::fidelity_for(endpoint)` matches the endpoint ASCII
//!   case-insensitively and is `Exact` only when the endpoint has at least one
//!   check, every check for that endpoint passed, and at least one behavioural
//!   suite covers it. Structural-only coverage stays `Unverified`.
//! - `Report::is_exact` is true only when the report has at least one suite, at
//!   least one behavioural suite, every suite has at least one check and every
//!   check passed. An empty report never certifies anything.
//! - `Report::merge` and `Report::extend` only append suites; they never
//!   upgrade a non-passing verdict.
//!
//! ## Limits
//!
//! - Conformance results are only as strong as their oracle; the harness does
//!   not invent expected behaviour, execute implementations or persist
//!   certificates.
//! - A certificate records the verdicts it was given. It does not prove that a
//!   behavioural suite exercised every behaviour of its endpoint, only that
//!   every check the suite ran passed.
//! - Structural coverage can block `Exact` for an endpoint (a failing
//!   structural check is still a non-passing check) but can never grant it on
//!   its own.
//! - `Certificate::suite` joins the names of every contributing suite, sorted
//!   and deduplicated, so aggregation across suites is order-independent.
//!
//! Because: parity is a claim about observed behaviour, so it must be earned
//! by passing checks from an oracle that can actually observe that behaviour.

#[path = "Conformance/Verdict.rs"]
mod Verdict_Impl;

pub use Verdict_Impl::Verdict;

#[path = "Conformance/OracleKind.rs"]
mod OracleKind_Impl;

pub use OracleKind_Impl::OracleKind;

#[path = "Conformance/Check.rs"]
mod Check_Impl;

pub use Check_Impl::Check;

#[path = "Conformance/Suite.rs"]
mod Suite_Impl;

pub use Suite_Impl::Suite;

#[path = "Conformance/Certificate.rs"]
mod Certificate_Impl;

pub use Certificate_Impl::Certificate;

#[path = "Conformance/CertificateKind.rs"]
mod CertificateKind_Impl;

pub use CertificateKind_Impl::{
	CertificateContainer,
	CertificateKind,
	CertificateNotice,
};

#[path = "Conformance/Report.rs"]
mod Report_Impl;

pub use Report_Impl::Report;

// Carrier subject Kind for one conformance check row.
Carrier::Define_Container_Kind!(CheckKind, "ConformanceCheck", Check);

/// Canonical Container row carrying one conformance check row as its Body.
pub type CheckContainer = Carrier::Container<CheckKind>;

/// Canonical Item-role alias for one conformance check row Container row.
pub type CheckNotice = Carrier::Notice<CheckKind>;

impl Check {
	/// Wraps one conformance check row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> CheckContainer {
		CheckContainer::From_Body(NoticeID.into(), self.clone())
	}
}

// Carrier subject Kind for one conformance suite row.
Carrier::Define_Container_Kind!(SuiteKind, "ConformanceSuite", Suite);

/// Canonical Container row carrying one conformance suite row as its Body.
pub type SuiteContainer = Carrier::Container<SuiteKind>;

/// Canonical Item-role alias for one conformance suite row Container row.
pub type SuiteNotice = Carrier::Notice<SuiteKind>;

impl Suite {
	/// Wraps one conformance suite row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> SuiteContainer {
		SuiteContainer::From_Body(NoticeID.into(), self.clone())
	}
}

// Carrier subject Kind for one conformance report row.
Carrier::Define_Container_Kind!(ReportKind, "ConformanceReport", Report);

/// Canonical Container row carrying one conformance report row as its Body.
pub type ReportContainer = Carrier::Container<ReportKind>;

/// Canonical Item-role alias for one conformance report row Container row.
pub type ReportNotice = Carrier::Notice<ReportKind>;

impl Report {
	/// Wraps one conformance report row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> ReportContainer {
		ReportContainer::From_Body(NoticeID.into(), self.clone())
	}
}
