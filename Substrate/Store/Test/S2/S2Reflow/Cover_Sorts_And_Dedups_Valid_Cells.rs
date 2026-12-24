//! # LibraryStore::Test::S2Reflow::Cover_Sorts_And_Dedups_Valid_Cells: Cover Sorts And Dedups Valid Cells
//!
//! ## Contract
//!
//! - `Fn` pins the `Cover_Sorts_And_Dedups_Valid_Cells` case as authored.

use std::path::Path;
use LibraryStore::Inventory::S2;
use crate::Support::Inventory::S2Reflow::Root::Const as Root;
use crate::Support::Inventory::S2Reflow::Child::Const as Child;

#[test]
fn Fn() {
	let Cover = Spatial::Cell::Region::Cover::Fn(&[
		String::from(Root),
		String::from(Child),
		String::from(Root),
		String::from("zz"),
	]);

	assert_eq!(Cover, "0c00000000000000,1000000000000000");
}
