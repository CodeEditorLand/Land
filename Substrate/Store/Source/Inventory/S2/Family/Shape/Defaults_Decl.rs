//! # LibraryStore::Inventory::S2::Family::Shape::Defaults_Decl: the stored seed shape: the `Texted` lexeme, at the face-0 root cell

/// The stored seed shape: the `Texted` lexeme, at the face-0 root cell.
pub(super) fn Fn() -> Vec<Type> {
	let Root = S2Root::Fn();

	let mut Row = Type {
		Arity: 3,

		Digest: String::new(),

		Emit_Digest: String::from("pending"),

		ID: String::from("S2Shape/Texted"),

		Kind: String::from("Shape"),

		Name: String::from("Texted"),

		Path: Root.clone(),

		Region: Root.clone(),

		Status: String::from("Draft"),
	};

	Row.Digest = Digest_For::Fn(&Row);

	vec![Row]
}

use super::*;
