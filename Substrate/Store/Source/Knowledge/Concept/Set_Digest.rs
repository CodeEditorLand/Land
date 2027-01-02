//! # LibraryStore::Knowledge::Concept::Set_Digest: the seal of a concept set: SHA-256 over `ID|Digest` lines sorted by `ID`

/// The seal of a concept set: SHA-256 over `ID|Digest` lines sorted by `ID`.
pub fn Fn(Rows: &[Type]) -> String {
	crate::Foundation::Family::Set_Digest::Fn(
		Rows,
		|Each| &Each.ID,
		|Each| &Each.Digest,
	)
}

use super::*;
