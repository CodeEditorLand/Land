//! # LibraryStore::Knowledge::Candidate::Admit: admit one candidate with its provenance: the tool that reviewed it and the input/output digests observed at admission

/// Admit one candidate with its provenance: the tool that reviewed it and
/// the input/output digests observed at admission. An admitted candidate
/// without provenance is refused by `Candidate_Admitted_Has_Digests`.
pub fn Fn(
	Store: &std::path::Path,

	ID: &str,

	Tool: &str,

	Input: &str,

	Output: &str,
) -> Result<Type, String> {
	if Tool.is_empty() || Input.is_empty() || Output.is_empty() {
		return Err(String::from(
			"admission needs a tool, an input digest and an output digest",
		));
	}

	let mut Row = Read(Store)?;

	let Index =
		S!(Let_Some(Row.iter().position(|Each| Each.ID == ID), Index, {
			return Err(format!("candidate `{ID}` is absent"));
		}));

	Row[Index].Status = String::from("Admitted");

	Row[Index].Tool = Tool.to_string();

	Row[Index].Input = Input.to_string();

	Row[Index].Output = Output.to_string();

	let One = Row[Index].clone();

	Write(Store, &Row)?;

	Ok(One)
}

use super::*;
