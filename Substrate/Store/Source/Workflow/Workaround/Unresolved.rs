//! # LibraryStore::Workflow::Workaround::Unresolved: resolve every workaround row's `Cause` (`Family/ID`) against the declared rows: `Obligation`, `Need` (keyed by tool) or `Decision`

/// Resolve every workaround row's `Cause` (`Family/ID`) against the declared
/// rows: `Obligation`, `Need` (keyed by tool) or `Decision`. Returns the
/// unresolved causes by row id; an empty list means every cause resolves.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<String>, String> {
	let Row = Read(Store)?;

	let Obligations = crate::Workflow::Obligation::Read(Store)?;

	let Needs = crate::Workflow::Need::Read(Store)?;

	let Decisions = crate::Workflow::Decision::Read(Store)?;

	let mut Out: Vec<String> = Vec::new();

	for Each in Row {
		let Some((Family, ID)) = Each.Cause.split_once('/') else {
			Out.push(format!(
				"{}: cause `{}` is not `Family/ID`",
				Each.ID, Each.Cause
			));

			continue;
		};

		if !(match Family {
			"Obligation" => Obligations.iter().any(|One| One.ID == ID),

			"Need" => Needs.iter().any(|One| One.Tool == ID),

			"Decision" => Decisions.iter().any(|One| One.ID == ID),

			_ => false,
		}) {
			Out.push(format!(
				"{}: cause `{}` does not resolve",
				Each.ID, Each.Cause
			));
		}
	}

	Ok(Out)
}

use super::*;
