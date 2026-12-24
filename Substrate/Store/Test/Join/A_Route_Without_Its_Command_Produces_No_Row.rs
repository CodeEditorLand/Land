//! # LibraryStore::Test::Join::A_Route_Without_Its_Command_Produces_No_Row: A Route Without Its Command Produces No Row
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Route_Without_Its_Command_Produces_No_Row` case as authored.

use std::path::Path;
use LibraryStore::Contract::Command;
use LibraryStore::Contract::Proxy;
use LibraryStore::Contract::Route;
use LibraryStore::Contract::Schema;
use LibraryStore::Contract::Service;

#[test]
fn Fn() {
	let Rows = LibraryStore::Inventory::Join::Command_Routes::Fn(&Route::Defaults(), &[]);

	assert!(Rows.is_empty());
}
