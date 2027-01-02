//! # LibraryStore::Flow::Hook::Attached: the hooks attached to one table and phase, ordered by `Order` then `ID`

/// The hooks attached to one table and phase, ordered by `Order` then `ID`.
pub fn Fn(
	Store: &std::path::Path,

	Table: &str,

	Phase: &str,
) -> Result<Vec<Type>, String> {
	let mut Out: Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Table == Table && Each.Phase == Phase)
		.collect();

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| {
		(Each.Order, Each.ID.clone())
	});

	Ok(Out)
}

use super::*;
