//! # LibraryStore::Flow::Schedule::Due: the schedules whose time has come at `Now`, ordered by `At` then `ID`

/// The schedules whose time has come at `Now`, ordered by `At` then `ID`.
pub fn Fn(Store: &std::path::Path, Now: &str) -> Result<Vec<Type>, String> {
	let mut Out: Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Reactive::Schedule::Due::Is_Due::Fn(&Each.At, Now))
		.collect();

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| {
		(Each.At.clone(), Each.ID.clone())
	});

	Ok(Out)
}

use super::*;
