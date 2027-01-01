//! # LibraryStore::Test::Rule::Unknown_Kind_And_Wrong_Arity_Are_Refused: Unknown Kind And Wrong Arity Are Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `Unknown_Kind_And_Wrong_Arity_Are_Refused` case as authored.

#[test]
fn Fn() {

	assert!(
		Rule::Validate::Fn(
			Path::new(""),

			&Rule_Row("R", "Rail/T", "Maybe", &["Rail/A"])
		)
		.is_err()
	);

	assert!(
		Rule::Validate::Fn(
			Path::new(""),

			&Rule_Row("R", "Rail/T", "Not", &["Rail/A", "Rail/B"])
		)
		.is_err()
	);

	assert!(
		Rule::Validate::Fn(
			Path::new(""),

			&Rule_Row("R", "Rail/T", "Implies", &["Rail/A"])
		)
		.is_err()
	);

	assert!(
		Rule::Validate::Fn(Path::new(""), &Rule_Row("R", "Rail/T", "All", &[]))
			.is_err()
	);
}

use std::path::Path;

use LibraryStore::Projection::{Probe, Rule};

use crate::Support::{
	Projection::Rule::Rule_Row::Fn as Rule_Row,
	Shared::Scratch::Fn as Scratch,
};
