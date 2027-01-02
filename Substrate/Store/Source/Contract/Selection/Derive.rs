//! # LibraryStore::Contract::Selection::Derive: solve the active selection from constraints: the one composition that provides every required capability id and none of the forbidden ids

/// Solve the active selection from constraints: the one composition that
/// provides every required capability id and none of the forbidden ids.
///
/// The solver consumes the constraint record: an empty host is refused; no
/// candidate names the first unsatisfied requirement and the compositions
/// tried; more than one candidate names the ambiguity and the candidate ids
/// rather than picking by order.
pub fn Fn(
	Wanted: &crate::Contract::Constraint::Type,

	Compositions: &[crate::Contract::Composition::Type],

	Capabilities: &[crate::Contract::Capability::Type],
) -> Result<Type, String> {
	if Wanted.Host.is_empty() {
		return Err(String::from("a selection needs a host"));
	}

	let Tried = Compositions
		.iter()
		.map(|Each| Each.ID.clone())
		.collect::<Vec<_>>()
		.join(", ");

	let Satisfies = |Each: &crate::Contract::Composition::Type| {
		Wanted.Required.iter().all(|ID| {
			crate::Contract::Composition::Provides_With::Fn(
				Capabilities,
				Each,
				ID,
			)
		}) && Wanted.Forbidden.iter().all(|ID| {
			!crate::Contract::Composition::Provides_With::Fn(
				Capabilities,
				Each,
				ID,
			)
		})
	};

	let Candidates: Vec<&crate::Contract::Composition::Type> =
		Compositions.iter().filter(|Each| Satisfies(Each)).collect();

	if Candidates.is_empty() {
		let Unsatisfied = Wanted
			.Required
			.iter()
			.map(|ID| ID.as_str())
			.find(|ID| {
				!Compositions.iter().any(|Each| {
					Satisfies(Each)
						&& crate::Contract::Composition::Provides_With::Fn(
							Capabilities,
							Each,
							ID,
						)
				})
			})
			.or_else(|| {
				Wanted.Forbidden.iter().map(|ID| ID.as_str()).find(|ID| {
					!Compositions.iter().any(|Each| {
						Satisfies(Each)
							&& !crate::Contract::Composition::Provides_With::Fn(
								Capabilities,
								Each,
								ID,
							)
					})
				})
			})
			.unwrap_or("the requested constraints");

		return Err(format!(
			"no composition satisfies the selection: `{Unsatisfied}` is \
			 unsatisfiable; tried: {Tried}"
		));
	}

	if Candidates.len() > 1 {
		let IDs = Candidates
			.iter()
			.map(|Each| Each.ID.clone())
			.collect::<Vec<_>>()
			.join(", ");

		return Err(format!(
			"selection is ambiguous: {} compositions satisfy the constraints \
			 ({IDs})",
			Candidates.len()
		));
	}

	Ok(Type {
		Composition: Candidates[0].ID.clone(),

		Host: Wanted.Host.clone(),

		ID: String::from("Active"),
	})
}

use super::*;
