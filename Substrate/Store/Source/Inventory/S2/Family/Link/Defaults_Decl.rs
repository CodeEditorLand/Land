//! # LibraryStore::Inventory::S2::Family::Link::Defaults_Decl: the stored seed link: the boot program file to its control-flow template

/// The stored seed link: the boot program file to its control-flow template.
pub(super) fn Fn() -> Vec<Type> {
	let mut Row = Type {
		Digest: String::new(),

		From: String::from(
			"Element/Rest/Configuration/Source/Rewrite/Program/Boot/Main.ts",
		),

		Kind: String::from("File"),

		To: String::from("ControlFlow/Boot.Advance"),
	};

	Row.Digest = Digest_For::Fn(&Row);

	vec![Row]
}

use super::*;
