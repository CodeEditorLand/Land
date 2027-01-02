//! # LibraryStore::Inventory::S2::Family::Invocation::Defaults_Decl: the stored seed invocation: the boot `Advance` call of the `Texted` shape

/// The stored seed invocation: the boot `Advance` call of the `Texted` shape.
pub(super) fn Fn() -> Vec<Type> {
	let mut Row = Type {
		Args: vec![String::from("Phase")],

		Digest: String::new(),

		ID: String::from("Boot.Advance.Invoke"),

		Result: String::from("pending"),

		Seq: 1,

		Sequence: String::from("S2Sequence/Boot.Advance"),

		Shape: String::from("S2Shape/Texted"),

		Site: String::from(
			"Element/Rest/Configuration/Source/Rewrite/Program/Boot/Main.ts:\
			 51",
		),
	};

	Row.Digest = Digest_For::Fn(&Row);

	vec![Row]
}

use super::*;
