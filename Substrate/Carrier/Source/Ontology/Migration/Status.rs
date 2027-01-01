//! # Carrier::Ontology::Migration::Status: typed migration lifecycle status
//!
//! ## Contract
//!
//! - `MigrationStatus::Enum` is the closed migration lifecycle: Unclassified,
//!   Reviewed, Mapped, Migrated, Deprecated, Removed
//!   (ALL/As_Str/From_Str/Rank/Score).
//! - A published manifest never carries Unclassified rows; the validator
//!   rejects them.
//!
//! ## Limits
//!
//! - Closed classification only; no state machine or persistence lives here.

// Closed migration lifecycle status for one inventoried type.
crate::Define_Closed_Module!(
	MigrationStatus,
	Default = Unclassified,
	Unclassified,
	Reviewed,
	Mapped,
	Migrated,
	Deprecated,
	Removed
);

impl MigrationStatus::Enum {
	/// Lifecycle rank in declared order (0..=5).
	pub const fn Rank(self) -> usize {
		match self {
			Self::Unclassified => 0,

			Self::Reviewed => 1,

			Self::Mapped => 2,

			Self::Migrated => 3,

			Self::Deprecated => 4,

			Self::Removed => 5,
		}
	}

	/// Portable migration progress score (0..=100).
	pub const fn Score(self) -> u8 {
		match self {
			Self::Unclassified => 0,

			Self::Reviewed => 20,

			Self::Mapped => 45,

			Self::Migrated => 100,

			Self::Deprecated => 70,

			Self::Removed => 0,
		}
	}
}
