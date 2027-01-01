//! # Carrier::Ontology::Migration::Compatibility: typed compatibility requirement
//!
//! ## Contract
//!
//! - `CompatibilityRequirement::Enum` is the closed compatibility contract for
//!   one migrated type: Unchanged, CanonicalAlias, RenamePropagate,
//!   RegenerateProjection, DeleteSuperseded, PreserveExternal.
//! - Canonical aliases/derived projections only; no legacy compatibility homes.
//!
//! ## Limits
//!
//! - Closed classification only; consumer updates live with each owning
//!   conversion task.

// Closed compatibility requirement for one inventoried type.
crate::Define_Closed_Module!(
	CompatibilityRequirement,
	Default = Unchanged,
	Unchanged,
	CanonicalAlias,
	RenamePropagate,
	RegenerateProjection,
	DeleteSuperseded,
	PreserveExternal
);

impl CompatibilityRequirement::Enum {
	/// Rank in declared order (0..=5).
	pub const fn Rank(self) -> usize {
		match self {
			Self::Unchanged => 0,

			Self::CanonicalAlias => 1,

			Self::RenamePropagate => 2,

			Self::RegenerateProjection => 3,

			Self::DeleteSuperseded => 4,

			Self::PreserveExternal => 5,
		}
	}
}
