//! # LibraryStore::Inventory::S2::Family::Sequence::Defaults_Decl: the stored seed sequence: the boot `Advance` invocation under the face-0 root

/// The stored seed sequence: the boot `Advance` invocation under the face-0
/// root.
pub(super) fn Fn() -> Vec<Type> {
	let Root = Spatial::Cell::Address::Key::Fn(1u64 << 60);

	let mut Row = Type {
		Digest: String::new(),

		ID: String::from("S2Sequence/Boot.Advance"),

		Path: Root.clone(),

		Region: Root,

		Steps: vec![String::from("Boot.Advance.Invoke")],
	};

	Row.Digest = Digest_For::Fn(&Row);

	vec![Row]
}

use super::*;
