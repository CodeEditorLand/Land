//! # LibraryStore::Test::S2Cell::Cells_Round_Trip_Through_The_Store: Cells Round Trip Through The Store
//!
//! ## Contract
//!
//! - `Fn` pins the `Cells_Round_Trip_Through_The_Store` case as authored.

#[test]
fn Fn() {

	let At = Scratch("s2-cell");

	S2::Family::Cell::Write(&At, &S2::Family::Cell::Defaults())
		.expect("writes cells");

	let Back = S2::Family::Cell::Read(&At).expect("reads cells");

	assert_eq!(Back.len(), 6);

	assert_eq!(Back[0].Level, 0);

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
