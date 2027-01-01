//! # LibraryStore::Test::Join::A_Route_Without_Its_Command_Produces_No_Row: A Route Without Its Command Produces No Row
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Route_Without_Its_Command_Produces_No_Row` case as
//!   authored.

#[test]
fn Fn() {

	assert!(
		LibraryStore::Inventory::Join::Command_Routes::Fn(
			&Route::Defaults(),

			&[]
		)
		.is_empty()
	);
}

use std::path::Path;

use LibraryStore::Contract::{Command, Proxy, Route, Schema, Service};
