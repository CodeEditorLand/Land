//! # LibraryStore::Foundation::Family::Set_Digest: the seal of a row set: SHA-256 over `ID|Digest` lines sorted by `ID`

/// The seal of a row set: SHA-256 over `ID|Digest` lines sorted by `ID`.
pub fn Fn<T>(
	Rows: &[T],

	ID: impl Fn(&T) -> &str,

	Digest: impl Fn(&T) -> &str,
) -> String {
	let mut Lines: Vec<String> = Rows
		.iter()
		.map(|Each| format!("{}|{}", ID(Each), Digest(Each)))
		.collect();

	Lines.sort();

	Projective::File::Digest_Of::Fn(&Lines.join("\n"))
}

use super::*;
