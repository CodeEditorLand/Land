//! # LibraryStore::Derived::Migration::Step: one declared schema migration step
//!
//! ## Contract
//!
//! - `MigrationStepType` MUST carry the kind, the schema versions `From` and
//!   `To`, the change name and the row transform; `From` MUST be lower than
//!   `To`.
//!
//! ## Limits
//!
//! - One step moves rows of one kind forward one schema range; chaining lives
//!   in `Derived::Migration::Steps`.

/// One schema migration step for a derived kind.
#[derive(Clone, Copy)]
pub struct MigrationStepType {
	/// The derived kind whose rows the step transforms.
	pub Kind: Kind::DerivedKindEnum,

	/// The schema version the step starts at.
	pub From: u32,

	/// The schema version the step ends at.
	pub To: u32,

	/// The stable change name reported by migration diagnostics.
	pub Change: &'static str,

	/// The row transform applied to every row of the kind.
	pub Apply: fn(&mut Row::DerivedRowType) -> Result<(), String>,
}

use crate::Derived::{Kind, Row};
