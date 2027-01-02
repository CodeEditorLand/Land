//! # Hosted::Derivation::Drift::Artifact::State: freshness state of one declared artifact path

/// Freshness state of one declared artifact path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {
	Fresh,

	Stale { Committed: u64, Fresh: u64 },

	Missing { Reason: String },

	Extra,
}
