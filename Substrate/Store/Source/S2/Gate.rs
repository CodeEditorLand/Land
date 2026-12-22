//! # LibraryStore::S2::Gate: the closure checks over the S2 rows
//!
//! ## Contract
//!
//! - `Check(Shapes, Invocations, Sequences, Flows, Policies)` MUST return every
//!   closure issue: dangling sequence/step/shape edges, stale covers,
//!   non-16-hex policy cells.
//! - `Run(Store)` MUST read the five tables and check them; no issue may be
//!   silently dropped; a stale cover MUST be reported by row id.
//!
//! ## Limits
//!
//! - One check turns a dangling edge into a named issue before rows are
//!   trusted.
//! - Check only; no repair.

use std::path::Path;

use crate::S2;

/// Check the five S2 tables for closure and stale covers.
pub fn Check(
	Shapes:&[S2::Shape::Type],

	Invocations:&[S2::Invocation::Type],

	Sequences:&[S2::Sequence::Type],

	Flows:&[S2::Flow::Type],

	Policies:&[S2::Policy::Type],
) -> Vec<String> {

	let mut Issues:Vec<String> = Vec::new();

	for Each in Invocations {
		if Each.Shape.is_empty() {
			Issues.push(format!("invocation `{}` has no shape", Each.ID));
		}

		if !Each.Sequence.is_empty()

			&& !Sequences.iter().any(|One| One.ID == Each.Sequence)

		{
			Issues.push(format!(
				"invocation `{}` names absent sequence `{}`",

				Each.ID, Each.Sequence
			));
		}
	}

	for Each in Sequences {
		for Step in &Each.Steps {
			if !Invocations.iter().any(|One| One.ID == *Step) {
				Issues.push(format!(
					"sequence `{}` names absent invocation `{Step}`",

					Each.ID
				));
			}
		}
	}

	for Each in Flows {
		for Step in &Each.Steps {
			if !Sequences.iter().any(|One| One.ID == *Step) {
				Issues.push(format!(
					"flow `{}` names absent sequence `{Step}`",

					Each.ID
				));
			}
		}
	}

	for ID in S2::Reflow::Stale_Sequences(Sequences) {
		Issues.push(format!("sequence `{ID}` cover disagrees with its path"));
	}

	for ID in S2::Reflow::Stale_Flows(Flows) {
		Issues.push(format!("flow `{ID}` cover disagrees with its path"));
	}

	for Each in Shapes {
		let Expected =
			Spatial::Cell::Cover(&Spatial::Cell::Path_Cells(&Each.Path));

		if Each.Region != Expected {
			Issues.push(format!(
				"shape `{}` cover disagrees with its path",

				Each.ID
			));
		}
	}

	for Each in Policies {
		if Spatial::Cell::Parse_Key(&Each.Cell).is_err() {
			Issues.push(format!(
				"policy `{}` cell is not a 16-hex key",

				Each.Rail
			));
		}
	}

	Issues
}

/// Read the five S2 tables from the store and run the closure check.
pub fn Run(Store:&Path) -> Result<Vec<String>, String> {

	let Shapes = S2::Shape::Read(Store)?;

	let Invocations = S2::Invocation::Read(Store)?;

	let Sequences = S2::Sequence::Read(Store)?;

	let Flows = S2::Flow::Read(Store)?;

	let Policies = S2::Policy::Read(Store)?;

	Ok(Check(&Shapes, &Invocations, &Sequences, &Flows, &Policies))
}
