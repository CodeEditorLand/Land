//! # LibraryStore::Test::Rule::Apply::An_Absent_Input_Refuses_By_Name: An Absent Input Refuses By Name
//!
//! ## Contract
//!
//! - `Fn` pins the `An_Absent_Input_Refuses_By_Name` case as authored.

#[test]
fn Fn() {
	let Rules = vec![Rule_Row("R", "Rail/T", "Any", &["Rail/Missing"])];

	let Error =
		Rule::Apply::Fn(&[], &Rules, 4).expect_err("absent rail refuses");

	assert!(
		Error.contains("Rail/Missing"),
		"the refusal names the absent rail: {Error}"
	);
}

use LibraryStore::Flow::Rail;
use LibraryStore::Projection::Rule;
use crate::Support::Projection::Rule::Rule_Row::Fn as Rule_Row;
