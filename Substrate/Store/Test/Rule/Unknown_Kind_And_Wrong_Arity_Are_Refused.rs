//! # LibraryStore::Test::Rule::Unknown_Kind_And_Wrong_Arity_Are_Refused: Unknown Kind And Wrong Arity Are Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `Unknown_Kind_And_Wrong_Arity_Are_Refused` case as authored.

use std::path::Path;
use LibraryStore::Projection::Probe;
use LibraryStore::Projection::Rule;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::Rule::Rule_Row::Fn as Rule_Row;

#[test]
fn Fn() {
	let Each = Rule_Row("R", "Rail/T", "Maybe", &["Rail/A"]);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());

	let Each = Rule_Row("R", "Rail/T", "Not", &["Rail/A", "Rail/B"]);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());

	let Each = Rule_Row("R", "Rail/T", "Implies", &["Rail/A"]);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());

	let Each = Rule_Row("R", "Rail/T", "All", &[]);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());
}
