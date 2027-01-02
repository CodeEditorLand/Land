//! # LibraryStore::Knowledge::Candidate::Admitted: the admitted candidates only: the view the product reads

/// The admitted candidates only: the view the product reads. A proposed row
/// is visible to review, never to derivation, emission or the build.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	Ok(Read(Store)?
		.into_iter()
		.filter(|Each| Each.Status == "Admitted")
		.collect())
}

use super::*;
