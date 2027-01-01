//! # Reactor::Coverage: runtime route classification, coverage reports and bounded gaps
//!
//! ## Contract
//!
//! - `Decision` MUST name the route chosen for a method: `Native`,
//!   `Alias(&str)`, `Generic`, `Delegate`, `DiscardAck` or `Unavailable`.
//! - `Rule` MUST match a method name and `Flags` by exact, namespace, prefix,
//!   suffix or predicate kind. `Policy::winning_rule` MUST pick the best match
//!   deterministically: exact > namespace/prefix (longest match wins) > suffix
//!   (longest match wins) > predicate > fallback; an earlier declared rule wins
//!   a tie.
//! - `Policy::classify` MUST return the winning rule's primary decision, or the
//!   declared fallback when no rule matches.
//! - `CoveragePlan` MUST assemble a policy with the set of available
//!   implementation ids. When a rule's primary decision needs an unavailable
//!   implementation it MUST fall through to the next declared decision in the
//!   rule chain and finally to `Unavailable`; it MUST never panic.
//! - `CoveragePlan::report` MUST count every sample by its final decision, list
//!   the `Unavailable` method names in sample order and report the gap count.
//! - `GapRing` MUST keep at most `capacity` distinct gap methods in a bounded
//!   `Ring`, count repeats per method, count evictions and total records, and
//!   never grow without bound; it MUST be safe to share across threads.
//!
//! ## Limits
//!
//! - Classification is by method name and caller-supplied flags only; the plan
//!   does not inspect arguments, execute handlers or know payload shapes.
//! - `available` holds implementation ids (`"native"`, `"delegate"`, ... or a
//!   specific id such as `"native:file"`); the plan owns no implementations.
//! - Rules and availability are fixed when a plan is assembled; a plan is an
//!   immutable in-process value.
//! - `GapRing` counts are per method within the retained window; `total` and
//!   `evicted` are cumulative scalars and evicted methods are no longer listed.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Coverage/Classification.rs"]
mod Classification_Impl;

pub use Classification_Impl::Classification;

#[path = "Coverage/Confidence.rs"]
mod Confidence_Impl;

pub use Confidence_Impl::Confidence;

#[path = "Coverage/CoveragePlan.rs"]
mod CoveragePlan_Impl;

pub use CoveragePlan_Impl::CoveragePlan;

#[path = "Coverage/CoverageReport.rs"]
mod CoverageReport_Impl;

pub use CoverageReport_Impl::CoverageReport;

#[path = "Coverage/Decision.rs"]
mod Decision_Impl;

pub use Decision_Impl::Decision;

#[path = "Coverage/Flags.rs"]
mod Flags_Impl;

pub use Flags_Impl::Flags;

#[path = "Coverage/GapEntry.rs"]
mod GapEntry_Impl;

pub use GapEntry_Impl::GapEntry;

#[path = "Coverage/GapRing.rs"]
mod GapRing_Impl;

pub use GapRing_Impl::GapRing;

#[path = "Coverage/Policy.rs"]
mod Policy_Impl;

pub use Policy_Impl::Policy;

#[path = "Coverage/RouteCounts.rs"]
mod RouteCounts_Impl;

pub use RouteCounts_Impl::RouteCounts;

#[path = "Coverage/Rule.rs"]
mod Rule_Impl;

pub use Rule_Impl::Rule;

#[path = "Coverage/RuleKind.rs"]
mod RuleKind_Impl;

pub use RuleKind_Impl::RuleKind;

// Carrier subject Kind for one retained coverage gap entry row.
Carrier::Define_Container_Kind!(GapEntryKind, "CoverageGapEntry", GapEntry);

/// Canonical Container row carrying one retained coverage gap entry row as its
/// Body.
pub type GapEntryContainer = Carrier::Container<GapEntryKind>;

/// Canonical Item-role alias for one retained coverage gap entry row Container
/// row.
pub type GapEntryNotice = Carrier::Notice<GapEntryKind>;

impl GapEntry {
	/// Wraps one retained coverage gap entry row in one canonical Container
	/// row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> GapEntryContainer {
		GapEntryContainer::From_Body(NoticeID.into(), self.clone())
	}
}

// Carrier subject Kind for one coverage report row.
Carrier::Define_Container_Kind!(
	CoverageReportKind,
	"CoverageReport",
	CoverageReport
);

/// Canonical Container row carrying one coverage report row as its Body.
pub type CoverageReportContainer = Carrier::Container<CoverageReportKind>;

/// Canonical Item-role alias for one coverage report row Container row.
pub type CoverageReportNotice = Carrier::Notice<CoverageReportKind>;

impl CoverageReport {
	/// Wraps one coverage report row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> CoverageReportContainer {
		CoverageReportContainer::From_Body(NoticeID.into(), self.clone())
	}
}

// Carrier subject Kind for one coverage plan row.
Carrier::Define_Container_Kind!(CoveragePlanKind, "CoveragePlan", CoveragePlan);

/// Canonical Container row carrying one coverage plan row as its Body.
pub type CoveragePlanContainer = Carrier::Container<CoveragePlanKind>;

/// Canonical Item-role alias for one coverage plan row Container row.
pub type CoveragePlanNotice = Carrier::Notice<CoveragePlanKind>;

impl CoveragePlan {
	/// Wraps one coverage plan row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> CoveragePlanContainer {
		CoveragePlanContainer::From_Body(NoticeID.into(), self.clone())
	}
}
