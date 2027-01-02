//! # LibraryStore::Inventory::S2::Family::Cell::Defaults_Decl: the six face root cells (level 0): the roots of the address hierarchy

/// The six face root cells (level 0): the roots of the address hierarchy.
pub(super) fn Fn() -> Vec<Type> {
	let mut Out: Vec<Type> = Vec::new();

	for Face in 0..6u64 {
		let ID = (Face << 61) | (1u64 << 60);

		let mut Each = Type {
			Cell: Spatial::Cell::Address::Key::Fn(ID),

			Digest: String::new(),

			Face: Face as u8,

			Family: String::from("S2Cell"),

			Kind: String::from("Root"),

			Level: 0,

			Parent: String::new(),

			Ref: format!("Face/{Face}"),

			Token: Spatial::Cell::Address::Token::Fn(ID),
		};

		Each.Digest = Digest_For::Fn(&Each);

		Out.push(Each);
	}

	Out
}

use super::*;
