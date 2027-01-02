//! # LibraryStore::Knowledge::Candidate::Transition: move one candidate to a new status (`Admitted`, `Refused`, `Retired`); returns the row

/// Move one candidate to a new status (`Admitted`, `Refused`, `Retired`);
/// returns the row. Admission is a separate actor's act, recorded here.
pub fn Fn(
	Store: &std::path::Path,

	ID: &str,

	Status: &str,
) -> Result<Type, String> {
	S!(Guard(
		["Proposed", "Admitted", "Refused", "Retired"].contains(&Status),
		format!("unknown candidate status `{Status}`")
	));

	let mut Row = Read(Store)?;

	let Index =
		S!(Let_Some(Row.iter().position(|Each| Each.ID == ID), Index, {
			return Err(format!("candidate `{ID}` is absent"));
		}));

	Row[Index].Status = Status.to_string();

	let One = Row[Index].clone();

	Write(Store, &Row)?;

	Ok(One)
}

use super::*;
