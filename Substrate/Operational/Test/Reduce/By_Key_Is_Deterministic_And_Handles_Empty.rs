//! # Operational::Test::Reduce::By_Key_Is_Deterministic_And_Handles_Empty: `By_Key::Fn` MUST be deterministic for the same input rows and handle an empty input
//!
//! ## Contract
//!
//! - `By_Key::Fn` MUST be deterministic for the same input rows and handle an
//!   empty input.
//!
//! ## Limits
//!
//! - One sample row set and the empty set only.

#[test]
fn Fn() {
	let Rows = vec![(2, "two"), (1, "one"), (2, "other")];

	let First = By_Key(Rows.clone(), |Row| Row.0);

	assert_eq!(First, By_Key(Rows, |Row| Row.0));

	assert_eq!(First, vec![(1, "one"), (2, "two")]);

	let Empty: Vec<(i32, &str)> = Vec::new();

	assert!(By_Key(Empty, |Row| Row.0).is_empty());
}

use Operational::Reduce::By_Key::Fn as By_Key;
