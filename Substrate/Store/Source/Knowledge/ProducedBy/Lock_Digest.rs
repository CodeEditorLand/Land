//! # LibraryStore::Knowledge::ProducedBy::Lock_Digest: the freeze lock digest for one variant, or the first non-`Build` lock when the variant is empty, or empty when the store has no lock

/// The freeze lock digest for one variant, or the first non-`Build` lock when
/// the variant is empty, or empty when the store has no lock.
pub fn Fn(Store: &std::path::Path, Variant: &str) -> String {
	let Locks = S!(crate::Build::Lock::Read(Store) |> Default);

	let Chosen = match Variant.is_empty() {
		true => None,

		false => Locks.iter().find(|Each| Each.Variant == Variant),
	};

	let Chosen = match Chosen {
		Some(Each) => Some(Each),

		None => Locks.iter().find(|Each| Each.Variant != "Build"),
	};

	match Chosen {
		Some(Each) => Each.Digest.clone(),

		None => String::new(),
	}
}

use super::*;
