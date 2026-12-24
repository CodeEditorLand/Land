//! # LibraryStore::Test::Join::S2_From_Surfaces_Groups_Invocations_Into_Plane_Sequences: S2 From Surfaces Groups Invocations Into Plane Sequences
//!
//! ## Contract
//!
//! - `Fn` pins the `S2_From_Surfaces_Groups_Invocations_Into_Plane_Sequences` case as authored.

use std::path::Path;
use LibraryStore::Contract::Command;
use LibraryStore::Contract::Proxy;
use LibraryStore::Contract::Route;
use LibraryStore::Contract::Schema;
use LibraryStore::Contract::Service;

#[test]
fn Fn() {
	let Row = |Plane:&str, Mechanism:&str, Key:&str, Method:&str| {
		let Plane = String::from(Plane);

		let Mechanism = String::from(Mechanism);

		let Key = String::from(Key);

		let Method = String::from(Method);

		LibraryStore::Inventory::Surface::Type {
			Derivation:String::from("test"),

			ID:LibraryStore::Inventory::Surface::Id_Of::Fn(&Plane, &Mechanism, &Key, &Method),

			Key,

			Mechanism,

			Method,

			Owner:String::new(),

			Plane,

			Provider:String::from("Unknown"),

			Signature:String::new(),

			Source:String::from("fixture.ts:1"),

			Status:String::from("Derived"),
		}
	};

	let Surfaces = vec![
		Row("RendererMain", "ipcRenderer", "vscode:message", "invoke"),
		Row("RendererMain", "channel-call", "statusbar:set", ""),
		Row("RendererExtHost", "vscode-api", "workspace.openTextDocument", ""),
	];

	let S2 = LibraryStore::Inventory::Join::S2_From_Surfaces::Fn(&Surfaces);

	assert_eq!(S2.Invocations.len(), 3);

	assert_eq!(S2.Sequences.len(), 2);

	let Main = S2
		.Sequences
		.iter()
		.find(|Each| Each.ID == "S2Sequence/RendererMain")
		.expect("one sequence per plane");

	assert_eq!(Main.Steps.len(), 2);

	assert!(
		LibraryStore::Inventory::S2::Family::Sequence::Validate(Path::new(""), Main).is_ok(),
		"the derived sequence validates"
	);

	let Invocation = S2
		.Invocations
		.iter()
		.find(|Each| {
			Each.ID
				== "Invocation/RendererMain/ipcRenderer/vscode:message/invoke"
		})
		.expect("the ipcRenderer call is an invocation");

	assert_eq!(Invocation.Sequence, "S2Sequence/RendererMain");

	assert_eq!(
		Invocation.Args,
		vec![String::from("vscode:message"), String::from("invoke")]
	);

	assert!(
		LibraryStore::Inventory::S2::Family::Invocation::Validate(Path::new(""), Invocation)
			.is_ok(),
		"the derived invocation validates"
	);

	let Flows = LibraryStore::Inventory::Join::Flows_From_Sequences::Fn(&S2.Sequences);

	assert_eq!(Flows.len(), 2);

	let Flow = Flows
		.iter()
		.find(|Each| Each.ID == "S2Flow/RendererMain")
		.expect("one flow per sequence");

	assert_eq!(Flow.Element, "Rest");

	assert_eq!(Flow.Steps, vec![String::from("S2Sequence/RendererMain")]);

	assert_eq!(Flow.Region, Main.Region);

	assert!(
		LibraryStore::Inventory::S2::Family::Flow::Validate(Path::new(""), Flow).is_ok(),
		"the derived flow validates"
	);
}
