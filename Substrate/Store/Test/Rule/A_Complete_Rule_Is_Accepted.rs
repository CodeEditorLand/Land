//! # LibraryStore::Test::Rule::A_Complete_Rule_Is_Accepted: A Complete Rule Is Accepted
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Complete_Rule_Is_Accepted` case as authored.

#[test]
fn Fn() {

	assert!(
		Rule::Validate::Fn(
			Path::new(""),

			&Rule_Row(
				"Telemetry.Marks",

				"Rail/Feature/Telemetry.Marks",

				"Any",

				&["Rail/Dev.Telemetry", "Rail/Profile/Debug"],
			)
		)
		.is_ok()
	);
}

use std::path::Path;

use LibraryStore::Projection::{Probe, Rule};

use crate::Support::{
	Projection::Rule::Rule_Row::Fn as Rule_Row,
	Shared::Scratch::Fn as Scratch,
};
