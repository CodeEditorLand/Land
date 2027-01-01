//! # Reactor::Capability: runtime capability requirements, fallback policies and feature plans
//!
//! ## Contract
//!
//! - `Capability` MUST be a cheap, copyable, ordered identifier for one logical
//!   capability or feature (`&'static str` newtype).
//! - `Fallback` MUST declare what a consumer does when a required capability is
//!   unavailable: `Legacy` (the caller's existing path handles it), `Degraded`
//!   (an explicit alternative implementation handles it) or `Unavailable`
//!   (answer with a structured unavailable result).
//! - `Requirement` MUST pair one capability with one fallback policy.
//! - `CapabilitySet` MUST be a sorted, duplicate-free set of available
//!   capability ids with `O(log n)` membership.
//! - `Route::Resolve(available, fallback)` MUST select `Route::Native` when the
//!   capability is available and otherwise the route named by the fallback
//!   policy (`Legacy`, `Degraded` or `Unavailable`).
//! - `Plan::assemble(requirements, available)` MUST resolve every requirement
//!   deterministically into a sorted `Resolution` list, keep the first declared
//!   requirement per capability, and never select `Route::Native` for a
//!   capability absent from `available`.
//! - `Plan::coverage()` MUST report totals for available, missing, fallback,
//!   legacy, degraded and unavailable routes plus the sorted missing capability
//!   ids.
//!
//! ## Compile time versus runtime
//!
//! Cargo features decide which code is compiled into the binary. A capability
//! plan decides which of the compiled implementations is used at runtime and
//! automatically selects the declared fallback when a required implementation
//! is absent. A plan never synthesizes missing code: `Legacy` relies on an
//! existing caller path, `Degraded` relies on an alternative implementation
//! that is already compiled, and `Unavailable` is a structured response.
//!
//! ## Limits
//!
//! - Plans are in-process, immutable values; assembling one is `O(n log n)` in
//!   the number of requirements and querying one route is `O(log n)`.
//! - `CapabilitySet` records availability by id only; it does not own or call
//!   implementations.
//! - Duplicate requirements for one capability keep the first declared fallback
//!   policy; later duplicates are ignored.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Capability/Capability.rs"]
mod Capability_Impl;

pub use Capability_Impl::Capability;

#[path = "Capability/CapabilitySet.rs"]
mod CapabilitySet_Impl;

pub use CapabilitySet_Impl::CapabilitySet;

#[path = "Capability/Coverage.rs"]
mod Coverage_Impl;

pub use Coverage_Impl::Coverage;

#[path = "Capability/Fallback.rs"]
mod Fallback_Impl;

pub use Fallback_Impl::Fallback;

#[path = "Capability/Plan.rs"]
mod Plan_Impl;

pub use Plan_Impl::Plan;

#[path = "Capability/Requirement.rs"]
mod Requirement_Impl;

pub use Requirement_Impl::Requirement;

#[path = "Capability/Resolution.rs"]
mod Resolution_Impl;

pub use Resolution_Impl::Resolution;

#[path = "Capability/Route.rs"]
mod Route_Impl;

pub use Route_Impl::Route;

// Carrier subject Kind for one capability requirement row.
Carrier::Define_Container_Kind!(
	RequirementKind,
	"CapabilityRequirement",
	Requirement
);

/// Canonical Container row carrying one capability requirement row as its Body.
pub type RequirementContainer = Carrier::Container<RequirementKind>;

/// Canonical Item-role alias for one capability requirement row Container row.
pub type RequirementNotice = Carrier::Notice<RequirementKind>;

impl Requirement {
	/// Wraps one capability requirement row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> RequirementContainer {
		RequirementContainer::From_Body(NoticeID.into(), self.clone())
	}
}

// Carrier subject Kind for one capability resolution row.
Carrier::Define_Container_Kind!(
	ResolutionKind,
	"CapabilityResolution",
	Resolution
);

/// Canonical Container row carrying one capability resolution row as its Body.
pub type ResolutionContainer = Carrier::Container<ResolutionKind>;

/// Canonical Item-role alias for one capability resolution row Container row.
pub type ResolutionNotice = Carrier::Notice<ResolutionKind>;

impl Resolution {
	/// Wraps one capability resolution row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> ResolutionContainer {
		ResolutionContainer::From_Body(NoticeID.into(), self.clone())
	}
}

// Carrier subject Kind for one capability plan row.
Carrier::Define_Container_Kind!(PlanKind, "CapabilityPlan", Plan);

/// Canonical Container row carrying one capability plan row as its Body.
pub type PlanContainer = Carrier::Container<PlanKind>;

/// Canonical Item-role alias for one capability plan row Container row.
pub type PlanNotice = Carrier::Notice<PlanKind>;

impl Plan {
	/// Wraps one capability plan row in one canonical Container row.
	pub fn Into_Container(&self, NoticeID: impl Into<String>) -> PlanContainer {
		PlanContainer::From_Body(NoticeID.into(), self.clone())
	}
}
