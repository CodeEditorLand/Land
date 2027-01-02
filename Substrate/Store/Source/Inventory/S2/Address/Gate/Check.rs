//! # LibraryStore::Inventory::S2::Address::Gate::Check: check the five S2 tables for closure and stale covers

/// Check the five S2 tables for closure and stale covers.
pub fn Fn(
	Shapes: &[S2::Family::Shape::Type],

	Invocations: &[S2::Family::Invocation::Type],

	Sequences: &[S2::Family::Sequence::Type],

	Flows: &[S2::Family::Flow::Type],

	Policies: &[S2::Family::Policy::Type],
) -> Vec<String> {
	let mut Issues: Vec<String> = Vec::new();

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

	for ID in S2::Address::Reflow::Stale_Sequences::Fn(Sequences) {
		Issues.push(format!("sequence `{ID}` cover disagrees with its path"));
	}

	for ID in S2::Address::Reflow::Stale_Flows::Fn(Flows) {
		Issues.push(format!("flow `{ID}` cover disagrees with its path"));
	}

	for Each in Shapes {
		if Each.Region
			!= Spatial::Cell::Region::Cover::Fn(
				&Spatial::Cell::Region::Path_Cells::Fn(&Each.Path),
			) {
			Issues.push(format!(
				"shape `{}` cover disagrees with its path",
				Each.ID
			));
		}
	}

	for Each in Policies {
		if Spatial::Cell::Address::Parse_Key::Fn(&Each.Cell).is_err() {
			Issues.push(format!(
				"policy `{}` cell is not a 16-hex key",
				Each.Rail
			));
		}
	}

	Issues
}

use super::*;
