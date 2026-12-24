//! # LibraryStore::Inventory::S2::Family::Policy::Defaults_Decl

use super::*;

/// The stored seed policies: the three rails the boot `Advance` template
/// ports, all on, at the face-0 root cell.
pub(super) fn Fn() -> Vec<Type> {
	let Root = Spatial::Cell::Address::Key::Fn(1u64 << 60);

	let Rails = [
		"Rail/Capability.TauriIPC",
		"Rail/Feature.Telemetry.Marks",
		"Rail/Policy.Catch",
	];

	let mut Out:Vec<Type> = Vec::new();

	for Rail in Rails {
		let mut Each = Type {
			Cell:Root.clone(),

			Digest:String::new(),

			Rail:String::from(Rail),

			State:String::from("On"),
		};

		Each.Digest = Digest_For::Fn(&Each);

		Out.push(Each);
	}

	Out
}
