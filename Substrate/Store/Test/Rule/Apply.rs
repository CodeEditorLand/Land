//! # LibraryStore::Test::Rule::Apply: the fixed-point rule fold, idempotence and refusal
//!
//! ## Contract
//!
//! - `Rule::Apply::Fn(<Existing>, <Rules>, <Budget>)` MUST derive rails for
//!   `All`, `Any`, `Not`, `Implies` and `Unless`, MUST be idempotent, and MUST
//!   refuse an absent input or a cycle exceeding `<Budget>` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The fold uses a fixed budget of 4 and two seed rails; larger graphs and
//!   budget boundaries are not covered.
//! - Refusals are checked for the named rail or phrase, not exact wording
//!   except where asserted.

use LibraryStore::{Rail, Rule};

use super::Rule_Row;

fn Rail_Row(ID:&str, State:&str) -> Rail::Type {

	Rail::Type {
		Digest:String::from("seed"),

		ID:String::from(ID),

		Seq:1,

		State:String::from(State),
	}
}

#[test]
fn Apply_Derives_Every_Kind_And_Is_Idempotent() {

	let Existing = vec![Rail_Row("Rail/A", "On"), Rail_Row("Rail/B", "Off")];

	let Rules = vec![
		Rule_Row("All", "Rail/All", "All", &["Rail/A", "Rail/B"]),

		Rule_Row("Any", "Rail/Any", "Any", &["Rail/A", "Rail/B"]),

		Rule_Row("Not", "Rail/Not", "Not", &["Rail/B"]),

		Rule_Row("Implies", "Rail/Implies", "Implies", &["Rail/A", "Rail/B"]),

		Rule_Row("Unless", "Rail/Unless", "Unless", &["Rail/A", "Rail/B"]),
	];

	let (Rails, Touches) =
		Rule::Apply::Fn(&Existing, &Rules, 4).expect("folds");

	let State = |ID:&str| {
		Rails.iter().find(|Each| Each.ID == ID).map(|Each| Each.State.clone())
	};

	assert_eq!(State("Rail/All").as_deref(), Some("Off"));

	assert_eq!(State("Rail/Any").as_deref(), Some("On"));

	assert_eq!(State("Rail/Not").as_deref(), Some("On"));

	assert_eq!(State("Rail/Implies").as_deref(), Some("Off"));

	assert_eq!(State("Rail/Unless").as_deref(), Some("On"));

	assert_eq!(Touches.len(), 5, "five derived rails changed");

	let (Again, Second) = Rule::Apply::Fn(&Rails, &Rules, 4).expect("refolds");

	assert!(Second.is_empty(), "a second run changes nothing");

	assert_eq!(Again.len(), Rails.len());

	for (A, B) in Again.iter().zip(Rails.iter()) {
		assert_eq!(A.Digest, B.Digest, "same state, same digest");
	}
}

#[test]
fn An_Absent_Input_Refuses_By_Name() {

	let Rules = vec![Rule_Row("R", "Rail/T", "Any", &["Rail/Missing"])];

	let Error =
		Rule::Apply::Fn(&[], &Rules, 4).expect_err("absent rail refuses");

	assert!(
		Error.contains("Rail/Missing"),

		"the refusal names the absent rail: {Error}"
	);
}

#[test]
fn A_Cycle_Is_Refused_By_The_Budget() {

	let Existing = vec![Rail_Row("Rail/A", "On")];

	let Rules = vec![Rule_Row("Flip", "Rail/A", "Not", &["Rail/A"])];

	let Error =
		Rule::Apply::Fn(&Existing, &Rules, 4).expect_err("cycle refuses");

	assert!(
		Error.contains("fixed point"),

		"the refusal names the fixed point: {Error}"
	);
}
