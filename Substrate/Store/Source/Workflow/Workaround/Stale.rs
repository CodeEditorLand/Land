//! # LibraryStore::Workflow::Workaround::Stale: workaround rows whose `Obligation` cause is `Closed` while the row is not `Retired`: the fix landed, so the row and its code must be gone

/// Workaround rows whose `Obligation` cause is `Closed` while the row is not
/// `Retired`: the fix landed, so the row and its code must be gone.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<String>, String> {
	let Row = Read(Store)?;

	let Obligations = crate::Workflow::Obligation::Read(Store)?;

	let mut Out: Vec<String> = Vec::new();

	for Each in Row {
		if Each.Status == "Retired" {
			continue;
		}

		let Some(("Obligation", ID)) = Each.Cause.split_once('/') else {
			continue;
		};

		if let Some(One) = Obligations.iter().find(|One| One.ID == ID) {
			if One.Status == "Closed" {
				Out.push(format!(
					"{}: cause `{}` is Closed but the workaround is {}",
					Each.ID, Each.Cause, Each.Status
				));
			}
		}
	}

	Ok(Out)
}

use super::*;
