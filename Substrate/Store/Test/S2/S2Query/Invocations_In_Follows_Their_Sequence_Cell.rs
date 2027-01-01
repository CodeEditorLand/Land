//! # LibraryStore::Test::S2Query::Invocations_In_Follows_Their_Sequence_Cell: Invocations In Follows Their Sequence Cell
//!
//! ## Contract
//!
//! - `Fn` pins the `Invocations_In_Follows_Their_Sequence_Cell` case as
//!   authored.

#[test]
fn Fn() {
	let Row = |Plane: &str, Mechanism: &str, Key: &str| {
		let Plane = String::from(Plane);

		let Mechanism = String::from(Mechanism);

		let Key = String::from(Key);

		LibraryStore::Inventory::Surface::Type {
			Derivation: String::from("test"),

			ID: LibraryStore::Inventory::Surface::ID_Of::Fn(
				&Plane, &Mechanism, &Key, "",
			),

			Key,

			Mechanism,

			Method: String::new(),

			Owner: String::new(),

			Plane,

			Provider: String::from("Unknown"),

			Signature: String::new(),

			Source: String::from("fixture.ts:1"),

			Status: String::from("Derived"),
		}
	};

	let S2 = LibraryStore::Inventory::Join::S2_From_Surfaces::Fn(&[
		Row("RendererMain", "ipcRenderer", "vscode:message"),
		Row("RendererMain", "channel-call", "statusbar:set"),
		Row("RendererExtHost", "vscode-api", "workspace.openTextDocument"),
	]);

	let Cell =
		Spatial::Cell::Embed::Cell_Of_Path::Fn(&["Plane", "RendererMain"])
			.unwrap();

	let Main = S2::Address::Query::Invocations_In::Fn(
		&S2.Invocations,
		&S2.Sequences,
		Cell,
	);

	assert_eq!(Main.len(), 2);

	assert!(
		Main.iter().all(|Each| Each.Sequence == "S2Sequence/RendererMain"),
		"only the plane's invocations: {:?}",
		Main.iter().map(|Each| &Each.Sequence).collect::<Vec<_>>()
	);

	assert_eq!(
		S2::Address::Query::Sequences_In::Fn(&S2.Sequences, Cell).len(),
		1
	);

	let Flows =
		LibraryStore::Inventory::Join::Flows_From_Sequences::Fn(&S2.Sequences);

	assert_eq!(S2::Address::Query::Flows_In::Fn(&Flows, Cell).len(), 1);
}

use LibraryStore::{Contract::Schema, Inventory::S2};

use crate::Support::Shared::Scratch::Fn as Scratch;
