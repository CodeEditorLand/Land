//! # LibraryStore::Test::S2Reflow::Cover_Sorts_And_Dedups_Valid_Cells: Cover Sorts And Dedups Valid Cells
//!
//! ## Contract
//!
//! - `Fn` pins the `Cover_Sorts_And_Dedups_Valid_Cells` case as authored.

#[test]
fn Fn() {

	assert_eq!(
		Spatial::Cell::Region::Cover::Fn(&[
			String::from(Root),

			String::from(Child),

			String::from(Root),

			String::from("zz"),
		]),

		"0c00000000000000,1000000000000000"
	);
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Inventory::S2Reflow::{
	Child::Const as Child,
	Root::Const as Root,
};
