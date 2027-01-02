//! # LibraryStore::Derived::Migration::All: the closed registry of migration steps
//!
//! ## Contract
//!
//! - Fn returns every registered migration step, generated from the single
//!   authored row list in Tabular::Storage::Table::Derived::Declarations
//!   (the same declaration that owns Kind, Schema and Codec).
//! - Every kind registers its 1 -> 2 CanonicalSlots step (default
//!   Canonicalize; per-kind override lives on the declaration row): the
//!   transform projects the legacy row through Derived::Slot::Decode and
//!   re-encodes it through Derived::Row::From_Container as canonical slot
//!   columns while preserving every legacy Body column for existing consumers.
//!
//! ## Limits
//!
//! - No hand-authored steps; steps are generated from the canonical declaration
//!   and a schema bump MUST update that declaration row in the same change.

/// Every registered migration step.
pub fn Fn() -> &'static [Step::MigrationStepType] {
	crate::Derived::Kind::Table::Steps
}

use super::Step;
