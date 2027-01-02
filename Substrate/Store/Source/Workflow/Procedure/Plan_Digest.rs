//! # LibraryStore::Workflow::Procedure::Plan_Digest: the digest of a whole plan: `Model::Digest_Of` over each step's `ID|Profile|Digest` joined by `;`

/// The digest of a whole plan: `Model::Digest_Of` over each step's
/// `ID|Profile|Digest` joined by `;`.
pub fn Fn(Steps: &[crate::Workflow::Step::Type]) -> String {
	let mut Lines: Vec<String> = Steps
		.iter()
		.map(|Each| format!("{}|{}|{}", Each.ID, Each.Profile, Each.Digest))
		.collect();

	// Sorted by line, so the digest is independent of slice order: a plan in
	// port order and the same rows read back in key order agree.
	Lines.sort();

	Projective::File::Digest_Of::Fn(&Lines.join(";"))
}

use super::*;
