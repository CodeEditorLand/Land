//! # LibraryStore::Contract::Capability::Derive: derive capabilities from source trees, keeping authored rows as overrides: an unauthored tree gets a capability with `Compiled: false` and derived tokens

/// Derive capabilities from the source trees, keeping the authored rows as
/// overrides: every tree without an authored capability becomes one
/// (`Compiled: false` until a composition selects it; `Tokens` derived from
/// the tree's distinctive ids).
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let Trees = S!(crate::Knowledge::Tree::Read(Store) |> Default);

	let mut Out: Vec<Type> = Defaults();

	for Tree in &Trees {
		let ID = ID_Of::Fn(&Tree.ID);

		if Out.iter().any(|Each| Each.ID == ID) {
			continue;
		}

		Out.push(Type {
			Compiled: false,
			Feature: Tree.ID.replace('-', "_"),
			ID,
			Provided_By: Tree.Element.clone(),
			Tokens: Tokens_Of::Fn(Store, Tree),
			Tree: Tree.ID.clone(),
		});
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

use super::*;
