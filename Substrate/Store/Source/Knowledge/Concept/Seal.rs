//! # LibraryStore::Knowledge::Concept::Seal

/// Seal the concept set into a `Freeze` row (`Variant = Build`,
/// `Kind = Concept`, `Target = concepts`, `Key = Set`, `Value` = the JSON
/// string of `Set_Digest`) so a `Lock` covers the concepts with the rest of
/// the variant's freezes.
pub fn Fn(
	Store:&std::path::Path,
) -> Result<crate::Build::Freeze::Type, String> {

	let Rows = Read(Store)?;

	let Value = serde_json::to_string(&Set_Digest::Fn(&Rows))
		.unwrap_or_else(|_| "\"\"".to_string());

	let mut Row = crate::Build::Freeze::Type {
		Derivation:String::from("Concept::Seal"),

		Digest:String::new(),

		ID:String::from("Build/Concept/concepts/Set"),

		Key:String::from("Set"),

		Kind:String::from("Concept"),

		Target:String::from("concepts"),

		Value,

		Variant:String::from("Build"),
	};

	Row.Digest = crate::Build::Freeze::Digest_For::Fn(&Row);

	Ok(Row)
}

use super::*;
