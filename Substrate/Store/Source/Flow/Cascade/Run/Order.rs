//! # LibraryStore::Flow::Cascade::Run::Order: the reducers the cascade drives, in dependency order: every `Kind: Reduce` reducer except this driver, ordered after the reducers whose writes it reads

/// The reducers the cascade drives, in dependency order: every `Kind: Reduce`
/// reducer (except this driver itself), ordered so a reducer runs after the
/// reducers whose writes it reads. Ties break by the declaration order in
/// `Reducer::Defaults()`, then by id.
pub fn Fn(Store: &Path) -> Result<Vec<String>, String> {
	let Stored = S!(crate::Flow::Reducer::Read(Store) |> Default);

	let Row = if Stored.is_empty() {
		crate::Flow::Reducer::Defaults()
	} else {
		Stored
	};

	let Defaults = crate::Flow::Reducer::Defaults();

	let Rank = |ID: &str| {
		S!(Or(Defaults.iter().position(|Each| Each.ID == ID), usize::MAX))
	};

	let mut Remaining: Vec<&crate::Flow::Reducer::Type> = Row
		.iter()
		.filter(|Each| Each.Kind == "Reduce" && Each.ID != "Cascade::Run")
		.collect();

	let mut Out: Vec<String> = Vec::new();

	while !Remaining.is_empty() {
		let mut Ready: Vec<&crate::Flow::Reducer::Type> = Remaining
			.iter()
			.copied()
			.filter(|Each| {
				!Remaining.iter().any(|Other| {
					Other.ID != Each.ID
						&& Other
							.Writes
							.iter()
							.any(|Write| Each.Reads.contains(Write))
				})
			})
			.collect();

		if Ready.is_empty() {
			let IDs: Vec<String> =
				Remaining.iter().map(|Each| Each.ID.clone()).collect();

			return Err(format!(
				"reducer graph has a cycle among: {}",
				IDs.join(", ")
			));
		}

		Ready.sort_by(|A, B| {
			Rank(&A.ID).cmp(&Rank(&B.ID)).then_with(|| A.ID.cmp(&B.ID))
		});

		let Next = Ready[0];

		Out.push(Next.ID.clone());

		Remaining.retain(|Each| Each.ID != Next.ID);
	}

	Ok(Out)
}

use super::*;
