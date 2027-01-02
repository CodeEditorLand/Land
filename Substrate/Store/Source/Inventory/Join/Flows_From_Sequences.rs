//! # LibraryStore::Inventory::Join::Flows_From_Sequences: one `S2Flow` per sequence: the flow's step, path and cover come from the sequence, and its element is the sequence's plane without the `S2Sequence/` prefix

/// One `S2Flow` per sequence: the flow's step is the sequence, its path and
/// cover are the sequence's, its element the sequence's plane (the
/// `S2Sequence/` prefix stripped).
pub fn Fn(
	Sequences: &[S2::Family::Sequence::Type],
) -> Vec<S2::Family::Flow::Type> {
	let mut Out: Vec<S2::Family::Flow::Type> = Vec::new();

	for Each in Sequences {
		let Plane =
			Each.ID.strip_prefix("S2Sequence/").unwrap_or(&Each.ID).to_string();

		let mut Flow = S2::Family::Flow::Type {
			Checks: Vec::new(),

			Digest: String::new(),

			Element: String::from("Rest"),

			ID: format!("S2Flow/{Plane}"),

			Inputs: Vec::new(),

			Outputs: Vec::new(),

			Parent: String::new(),

			Path: Each.Path.clone(),

			Reducer: String::from("FlowProjection::Project"),

			Region: Each.Region.clone(),

			Steps: vec![Each.ID.clone()],
		};

		Flow.Digest = S2::Family::Flow::Digest_For::Fn(&Flow);

		Out.push(Flow);
	}

	Out.sort_by(|A, B| A.ID.cmp(&B.ID));

	Out
}

use super::*;
