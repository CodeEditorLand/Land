//! # LibraryStore::Inventory::S2::Family::Flow::Defaults_Decl: the stored seed flow: the boot `Advance` sequence owned by Rest

/// The stored seed flow: the boot `Advance` sequence owned by Rest.
pub(super) fn Fn() -> Vec<Type> {
	let Root = Spatial::Cell::Address::Key::Fn(1u64 << 60);

	let mut Row = Type {
		Checks: Vec::new(),

		Digest: String::new(),

		Element: String::from("Rest"),

		ID: String::from("S2Flow/Boot.Advance"),

		Inputs: vec![String::from("Phase")],

		Outputs: vec![String::from("mark")],

		Parent: String::new(),

		Path: Root.clone(),

		Reducer: String::from("FlowProjection::Project"),

		Region: Root,

		Steps: vec![String::from("S2Sequence/Boot.Advance")],
	};

	Row.Digest = Digest_For::Fn(&Row);

	vec![Row]
}

use super::*;
