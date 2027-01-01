//! # LibraryStore::Derived::Migration::Transform: apply a step chain to one row in memory
//!
//! ## Contract
//!
//! - `Fn(<Row>, <Steps>) -> Result<(), String>` MUST apply each step in order,
//!   refusing a step whose kind differs from the row's kind.
//!
//! ## Limits
//!
//! - Pure in-memory transform; validation of the transformed row against the
//!   declared schema stays with the caller (`Derived::Read` and
//!   `Derived::Migration::Apply`).

/// Apply a validated step chain to one row.
pub fn Fn(
	Row: &mut Row::DerivedRowType,

	Steps: &[Step::MigrationStepType],
) -> Result<(), String> {
	for Step in Steps {
		if Step.Kind != Row.Kind {
			return Err(format!(
				"migration step `{}` for kind `{}` cannot transform a `{}` row",
				Step.Change,
				Step.Kind.Name(),
				Row.Kind.Name()
			));
		}

		(Step.Apply)(Row)?;
	}

	Ok(())
}

use super::Step;
use crate::Derived::Row;
