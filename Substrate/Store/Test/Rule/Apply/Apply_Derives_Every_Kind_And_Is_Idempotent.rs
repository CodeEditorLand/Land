//! # LibraryStore::Test::Rule::Apply::Apply_Derives_Every_Kind_And_Is_Idempotent: Apply Derives Every Kind And Is Idempotent
//!
//! ## Contract
//!
//! - `Fn` pins the `Apply_Derives_Every_Kind_And_Is_Idempotent` case as authored.

#[test]
fn Fn() {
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

use LibraryStore::Flow::Rail;
use LibraryStore::Projection::Rule;
use crate::Support::Projection::Rule::Rule_Row::Fn as Rule_Row;
use crate::Support::Projection::Rule::Rail_Row::Fn as Rail_Row;
