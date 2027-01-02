//! # LibraryStore::Build::Lock::Seal: seal one `Lock` row per variant that has freezes: `{Variant}/Current` with the freeze count and `Freeze::Set_Digest`

/// Seal one `Lock` row per variant that has freezes: `{Variant}/Current`
/// with the freeze count and `Freeze::Set_Digest`.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let Freezes = crate::Build::Freeze::Read(Store)?;

	let mut Variants: Vec<String> =
		Freezes.iter().map(|Each| Each.Variant.clone()).collect();

	Variants.sort();

	Variants.dedup();

	let mut Out: Vec<Type> = Vec::new();

	for Variant in Variants {
		let Row = crate::Build::Freeze::For_Variant::Fn(Store, &Variant)?;

		Out.push(Type {
			Count: Row.len() as u32,
			Derivation: "Lock::Seal".to_string(),
			Digest: crate::Build::Freeze::Set_Digest::Fn(&Row),
			ID: format!("{Variant}/Current"),
			Variant: Variant.clone(),
		});
	}

	Ok(Out)
}

use super::*;
