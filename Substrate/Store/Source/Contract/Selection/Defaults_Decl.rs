//! # LibraryStore::Contract::Selection::Defaults_Decl: the default selection, derived from the default `Constraint` constraints

/// The default selection, derived from the default `Constraint` constraints.
pub(super) fn Fn() -> Vec<Type> {
	let Wanted = crate::Contract::Constraint::Defaults();

	let Active =
		S!(Let_Some(Wanted.iter().find(|Each| Each.ID == "Active"), Active, {
			return Vec::new();
		}));

	let Compositions = crate::Contract::Composition::Defaults();

	let Capabilities = crate::Contract::Capability::Defaults();

	match Derive::Fn(Active, &Compositions, &Capabilities) {
		Ok(Row) => vec![Row],

		Err(_) => Vec::new(),
	}
}

use super::*;
