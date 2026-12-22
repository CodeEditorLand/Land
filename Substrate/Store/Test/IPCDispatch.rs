//! # LibraryStore::Test::IPCDispatch: the Route table emitted as a dispatch match
//!
//! ## Contract
//!
//! - `Emit::Route_Dispatch(<Routes>, <Capabilities>)` MUST emit a `pub fn
//!   Dispatch(Command: &str)` match containing every `Routed` route, with
//!   capability-gated arms under their `cfg`.
//! - A `Stub` route MUST NOT produce a dispatch arm.
//! - The emitted text MUST be deterministic for identical rows.
//! - Refuses a route naming an unknown capability (mechanism: `Result` from
//!   `Emit::Route_Dispatch`).
//!
//! ## Limits
//!
//! - Assertions are substring checks against the default routes and
//!   capabilities; the emitted Rust is not compiled.
//! - Only one unknown-capability refusal is exercised.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryStore::Emit;

#[test]
fn routed_routes_become_dispatch_arms() {
	let Routes = LibraryStore::Route::Defaults();

	let Capabilities = LibraryStore::Capability::Defaults();

	let Text = Emit::Route_Dispatch(&Routes, &Capabilities)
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

	Stub.push(LibraryStore::Route::Type {
		Capability:String::new(),
		Command:String::from("x.stub"),
		Handler:String::from("StubHandler"),
		Owner:String::from("Mountain"),
		State:String::from("Stub"),
	});

	let Stub_Text =
		Emit::Route_Dispatch(&Stub, &Capabilities).expect("emits stubs");

	assert!(!Stub_Text.contains("x.stub"));

	// Deterministic: same rows, same bytes.
	assert_eq!(
		Text,
		Emit::Route_Dispatch(&Routes, &Capabilities).expect("emits again")
	);
}

#[test]
fn a_route_with_an_unknown_capability_is_refused() {
	let mut Routes = LibraryStore::Route::Defaults();

	Routes.push(LibraryStore::Route::Type {
		Capability:String::from("NoSuch"),
		Command:String::from("x.y"),
		Handler:String::from("X"),
		Owner:String::from("Mountain"),
		State:String::from("Routed"),
	});

	assert!(
		Emit::Route_Dispatch(&Routes, &LibraryStore::Capability::Defaults())
			.is_err()
	);
}
