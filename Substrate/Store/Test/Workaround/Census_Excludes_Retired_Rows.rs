//! # LibraryStore::Test::Workaround::Census_Excludes_Retired_Rows: Census Excludes Retired Rows
//!
//! ## Contract
//!
//! - `Fn` pins the `Census_Excludes_Retired_Rows` case as authored.

#[test]
fn Fn() {

	let At = Scratch("workaround-census");

	let mut Open = Row();

	Open.ID = String::from("Rest/Open");

	let mut Retiring = Row();

	Retiring.ID = String::from("Rest/Retiring");

	Retiring.Status = String::from("Retiring");

	let mut Retired = Row();

	Retired.ID = String::from("RetiredOnly/Retired");

	Retired.Element = String::from("RetiredOnly");

	Retired.Status = String::from("Retired");

	Workaround::Write(&At, &[Open, Retiring, Retired])
		.expect("writes workarounds");

	assert_eq!(
		Workaround::Census::Fn(&At).expect("census"),

		vec![(String::from("Rest"), 2)],

		"retired rows leave the census"
	);

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::Workflow::Workaround;

use crate::Support::{
	Shared::Scratch::Fn as Scratch,
	Workflow::Workaround::Row::Fn as Row,
};
