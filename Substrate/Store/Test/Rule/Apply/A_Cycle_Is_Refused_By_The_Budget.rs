//! # LibraryStore::Test::Rule::Apply::A_Cycle_Is_Refused_By_The_Budget: A Cycle Is Refused By The Budget
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Cycle_Is_Refused_By_The_Budget` case as authored.

#[test]
fn Fn() {
	let Existing = vec![Rail_Row("Rail/A", "On")];

	let Rules = vec![Rule_Row("Flip", "Rail/A", "Not", &["Rail/A"])];

	let Error =
		Rule::Apply::Fn(&Existing, &Rules, 4).expect_err("cycle refuses");

	assert!(
		Error.contains("fixed point"),
		"the refusal names the fixed point: {Error}"
	);
}

use LibraryStore::Flow::Rail;
use LibraryStore::Projection::Rule;
use crate::Support::Projection::Rule::Rule_Row::Fn as Rule_Row;
use crate::Support::Projection::Rule::Rail_Row::Fn as Rail_Row;
