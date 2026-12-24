//! # LibraryStore::Test::Rule::A_Complete_Rule_Is_Accepted: A Complete Rule Is Accepted
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Complete_Rule_Is_Accepted` case as authored.

use std::path::Path;
use LibraryStore::Projection::Probe;
use LibraryStore::Projection::Rule;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::Rule::Rule_Row::Fn as Rule_Row;

#[test]
fn Fn() {
	let Each = Rule_Row(
		"Telemetry.Marks",
		"Rail/Feature/Telemetry.Marks",
		"Any",
		&["Rail/Dev.Telemetry", "Rail/Profile/Debug"],
	);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_ok());
}
