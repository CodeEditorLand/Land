//! # LibraryStore::Derived::Migration::Steps: the contiguous step chain for one kind
//!
//! ## Contract
//!
//! - `Fn(<Kind>, <From>, <To>) -> Result<Vec<Step::Type>, String>` MUST return
//!   an empty vector when `From == To`, refuse `From > To` as a downgrade, and
//!   otherwise chain registered steps of the kind from `From` to `To`; a gap or
//!   an overshooting step MUST be refused by name.
//!
//! ## Limits
//!
//! - Pure lookup over `Derived::Migration::All`; no row or store I/O.

/// The contiguous migration chain for one kind from `From` to `To`.
pub fn Fn(
	Kind:Kind::DerivedKindEnum,

	From:u32,

	To:u32,
) -> Result<Vec<Step::MigrationStepType>, String> {

	if From == To {
		return Ok(Vec::new());
	}

	if From > To {
		return Err(format!(
			"derived kind `{}` cannot migrate schema version {From} down to {To}",

			Kind.Name()
		));
	}

	let mut Out:Vec<Step::MigrationStepType> = Vec::new();

	let mut Cursor = From;

	while Cursor < To {
		let Some(Step) = All::Fn()
			.iter()
			.find(|Each| {
				Each.Kind == Kind && Each.From == Cursor && Each.To > Cursor
			})
			.copied()

		else {
			return Err(format!(
				"derived kind `{}` has no migration step from schema version {Cursor} to {To}",

				Kind.Name()
			));
		};

		if Step.To > To {
			return Err(format!(
				"derived kind `{}` migration step `{}` overshoots schema version {To}",

				Kind.Name(),

				Step.Change
			));
		}

		Out.push(Step);

		Cursor = Step.To;
	}

	Ok(Out)
}

use super::{All, Step};

use crate::Derived::Kind;
