//! # LibraryStore::Test::IPCDispatch::a_route_with_an_unknown_capability_is_refused: a route with an unknown capability is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `a_route_with_an_unknown_capability_is_refused` case as
//!   authored.

#[test]
fn Fn() {
	let mut Routes = LibraryStore::Contract::Route::Defaults();

	Routes.push(LibraryStore::Contract::Route::Type {
		Capability: String::from("NoSuch"),
		Command: String::from("x.y"),
		Handler: String::from("X"),
		Owner: String::from("Mountain"),
		State: String::from("Routed"),
	});

	assert!(
		Emit::Route_Dispatch::Fn(
			&Routes,
			&LibraryStore::Contract::Capability::Defaults()
		)
		.is_err()
	);
}

use LibraryStore::Build::Emit;
