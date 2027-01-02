//! # LibraryStore::Inventory::Join::S2_From_Surfaces: derive `S2Invocation` and `S2Sequence` rows from the surface inventory: surfaces are grouped by plane, sorted by id and numbered per plane

/// Derive `S2Invocation` and `S2Sequence` rows from the surface inventory:
/// surfaces are grouped by plane, sorted by id and numbered per plane; each
/// plane becomes one sequence whose path and cover are the plane's level-1
/// cell (`S2Cell::Key_Of(plane, 1)`).
pub fn Fn(Surfaces: &[Surface::Type]) -> Surface_S2 {
	let mut By_Plane: bbtree::unsync::BBTreeMap<String, Vec<&Surface::Type>> =
		bbtree::unsync::BBTreeMap::new();

	for Each in Surfaces {
		if Each.Status != "Derived" {
			continue;
		}

		By_Plane.entry(Each.Plane.clone()).or_default().push(Each);
	}

	let mut Invocations: Vec<S2::Family::Invocation::Type> = Vec::new();

	let mut Sequences: Vec<S2::Family::Sequence::Type> = Vec::new();

	for (Plane, mut Row) in By_Plane {
		Row.sort_by(|A, B| A.ID.cmp(&B.ID));

		let Sequence_ID = format!("S2Sequence/{Plane}");

		let mut Steps: Vec<String> = Vec::new();

		for (Index, Each) in Row.iter().enumerate() {
			let ID = format!("Invocation/{}", Each.ID);

			let mut Args: Vec<String> = Vec::new();

			if !Each.Key.is_empty() {
				Args.push(Each.Key.clone());
			}

			if !Each.Method.is_empty() {
				Args.push(Each.Method.clone());
			}

			let mut Invocation = S2::Family::Invocation::Type {
				Args,

				Digest: String::new(),

				ID: ID.clone(),

				Result: String::new(),

				Seq: (Index + 1) as u64,

				Sequence: Sequence_ID.clone(),

				Shape: format!("S2Shape/{}", Each.Mechanism),

				Site: Each.Source.clone(),
			};

			Invocation.Digest =
				S2::Family::Invocation::Digest_For::Fn(&Invocation);

			Steps.push(ID);

			Invocations.push(Invocation);
		}

		let mut Sequence = S2::Family::Sequence::Type {
			Digest: String::new(),

			ID: Sequence_ID,

			Path: Spatial::Cell::Embed::Key_Of_Path::Fn(&["Plane", &Plane])
				.unwrap_or_else(|_| {
					Spatial::Cell::Embed::Key_Of::Fn(&Plane, 1)
				}),

			Region: String::new(),

			Steps,
		};

		Sequence.Region = Spatial::Cell::Region::Cover::Fn(
			&Spatial::Cell::Region::Path_Cells::Fn(&Sequence.Path),
		);

		Sequence.Digest = S2::Family::Sequence::Digest_For::Fn(&Sequence);

		Sequences.push(Sequence);
	}

	Invocations.sort_by(|A, B| A.ID.cmp(&B.ID));

	Sequences.sort_by(|A, B| A.ID.cmp(&B.ID));

	Surface_S2 { Invocations, Sequences }
}

use super::*;
