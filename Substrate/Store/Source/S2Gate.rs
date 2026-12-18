//! # Store::S2Gate: the closure checks over the S2 rows
//!
//! ## What this is
//!
//! `Check(Shapes, Invocations, Sequences, Flows, Policies)` returns the list
//! of closure issues: an invocation whose sequence is absent, a sequence step
//! or flow step whose target row is absent, an invocation without a shape, a
//! cover that disagrees with its path (`S2Reflow` stale), or a policy cell
//! that is not a 16-hex key. `Run(Store)` reads the five tables and checks
//! them.
//!
//! ## Why it exists
//!
//! S2 on S2 composes only when every edge resolves: shape <- invocation <-
//! sequence <- flow. One check function turns a dangling edge into a named
//! issue before the rows are trusted.
//!
//! ## What it refuses
//!
//! - An issue silently dropped: every gap is one `String` in the result.
//! - A stale cover: reported by row id.

use std::path::Path;

use crate::{S2Flow, S2Invocation, S2Policy, S2Reflow, S2Sequence, S2Shape};

/// Check the five S2 tables for closure and stale covers.
pub fn Check(
	Shapes:&[S2Shape::Type],

	Invocations:&[S2Invocation::Type],

	Sequences:&[S2Sequence::Type],

	Flows:&[S2Flow::Type],

	Policies:&[S2Policy::Type],
) -> Vec<String> {
	let mut Issues:Vec<String> = Vec::new();

	for Each in Invocations {
		if Each.Shape.is_empty() {
			Issues.push(format!("invocation `{}` has no shape", Each.Id));
		}

		if !Each.Sequence.is_empty()
			&& !Sequences.iter().any(|One| One.Id == Each.Sequence)
		{
			Issues.push(format!(
				"invocation `{}` names absent sequence `{}`",
				Each.Id, Each.Sequence
			));
		}
	}

	for Each in Sequences {
		for Step in &Each.Steps {
			if !Invocations.iter().any(|One| One.Id == *Step) {
				Issues.push(format!(
					"sequence `{}` names absent invocation `{Step}`",
					Each.Id
				));
			}
		}
	}

	for Each in Flows {
		for Step in &Each.Steps {
			if !Sequences.iter().any(|One| One.Id == *Step) {
				Issues.push(format!(
					"flow `{}` names absent sequence `{Step}`",
					Each.Id
				));
			}
		}
	}

	for Id in S2Reflow::Stale_Sequences(Sequences) {
		Issues.push(format!("sequence `{Id}` cover disagrees with its path"));
	}

	for Id in S2Reflow::Stale_Flows(Flows) {
		Issues.push(format!("flow `{Id}` cover disagrees with its path"));
	}

	for Each in Shapes {
		let Expected = S2Reflow::Cover(&S2Reflow::Path_Cells(&Each.Path));

		if Each.Region != Expected {
			Issues.push(format!(
				"shape `{}` cover disagrees with its path",
				Each.Id
			));
		}
	}

	for Each in Policies {
		if crate::S2Cell::Parse_Key(&Each.Cell).is_err() {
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
	let Shapes = S2Shape::Read(Store)?;

	let Invocations = S2Invocation::Read(Store)?;

	let Sequences = S2Sequence::Read(Store)?;

	let Flows = S2Flow::Read(Store)?;

	let Policies = S2Policy::Read(Store)?;

	Ok(Check(&Shapes, &Invocations, &Sequences, &Flows, &Policies))
}
