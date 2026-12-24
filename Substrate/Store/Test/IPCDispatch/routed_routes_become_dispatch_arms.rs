//! # LibraryStore::Test::IPCDispatch::routed_routes_become_dispatch_arms: routed routes become dispatch arms
//!
//! ## Contract
//!
//! - `Fn` pins the `routed_routes_become_dispatch_arms` case as authored.

use LibraryStore::Build::Emit;

#[test]
fn Fn() {
	let Routes = LibraryStore::Contract::Route::Defaults();

	let Capabilities = LibraryStore::Contract::Capability::Defaults();

	let Text = Emit::Route_Dispatch::Fn(&Routes, &Capabilities)
		.expect("emits the dispatch");

	assert!(Text.contains("pub fn Dispatch(Command: &str)"));

	assert!(Text.contains(
		"\"workbench.action.files.openFile\" => Some((\"OpenFile\", \
		 \"Mountain\"))"
	));

	// The capability-gated route sits under its Rail attribute.
	assert!(Text.contains("#[Rail::when(\"Capability/CommandRelay\")]"));

	assert!(Text.contains(
		"\"workbench.action.closeActiveEditor\" => Some((\"CloseDocument\", \
		 \"Sky\"))"
	));

	// A routed capability-gated route has a dispatch arm.
	assert!(Text.contains(
		"\"workbench.action.openWalkthrough\" => Some((\"OpenWalkthrough\", \
		 \"Sky\"))"
	));

	// A Stub route has no dispatch arm.
	let mut Stub = Routes.clone();

	Stub.push(LibraryStore::Contract::Route::Type {
		Capability:String::new(),
		Command:String::from("x.stub"),
		Handler:String::from("StubHandler"),
		Owner:String::from("Mountain"),
		State:String::from("Stub"),
	});

	let Stub_Text =
		Emit::Route_Dispatch::Fn(&Stub, &Capabilities).expect("emits stubs");

	assert!(!Stub_Text.contains("x.stub"));

	// Deterministic: same rows, same bytes.
	assert_eq!(
		Text,
		Emit::Route_Dispatch::Fn(&Routes, &Capabilities).expect("emits again")
	);
}
