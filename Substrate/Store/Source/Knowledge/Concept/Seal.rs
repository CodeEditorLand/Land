//! # LibraryStore::Knowledge::Concept::Seal: seal the concept set into a `Freeze` row (`Variant = Build`, `Kind = Concept`, `Target = concepts`, `Key = Set`) so a `Lock` covers the concepts

/// Seal the concept set into a `Freeze` row (`Variant = Build`,
/// `Kind = Concept`, `Target = concepts`, `Key = Set`, `Value` = the canonical
/// set digest) so a `Lock` covers the concepts with the rest of the
/// variant's freezes.
pub fn Fn(
	Store: &std::path::Path,
) -> Result<crate::Build::Freeze::Type, String> {
	let Rows = Read(Store)?;

	let Value = Set_Digest::Fn(&Rows);

	let mut Row = crate::Build::Freeze::Type {
		Derivation: String::from("Concept::Seal"),

		Digest: String::new(),

		ID: String::from("Build/Concept/concepts/Set"),

		Key: String::from("Set"),

		Kind: String::from("Concept"),

		Target: String::from("concepts"),

		Value,

		Variant: String::from("Build"),
	};

	Row.Digest = crate::Build::Freeze::Digest_For::Fn(&Row);

	Ok(Row)
}

use super::*;
