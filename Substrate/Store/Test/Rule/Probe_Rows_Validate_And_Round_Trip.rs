//! # LibraryStore::Test::Rule::Probe_Rows_Validate_And_Round_Trip: Probe Rows Validate And Round Trip
//!
//! ## Contract
//!
//! - `Fn` pins the `Probe_Rows_Validate_And_Round_Trip` case as authored.

#[test]
fn Fn() {
	let Each = Probe::Type {
		ID: String::from("Boot.Advance.Sent"),

		Point: String::from("sent"),

		Rail: String::from("Rail/Feature/Telemetry.Marks"),

		Tag: String::from("land:wb:phase:{Phase}:sent"),

		Template: String::from("ControlFlow/Boot.Advance"),
	};

	assert!(Probe::Validate(Path::new(""), &Each).is_ok());

	let mut Bad = Each.clone();

	Bad.Tag.clear();

	assert!(Probe::Validate(Path::new(""), &Bad).is_err());

	let At = Scratch("rule");

	Rule::Write(&At, &[Rule_Row("Not", "Rail/Not", "Not", &["Rail/B"])])
		.expect("writes rules");

	Probe::Write(&At, &[Each]).expect("writes probes");

	assert_eq!(Rule::Read(&At).expect("reads rules").len(), 1);

	assert_eq!(Probe::Read(&At).expect("reads probes").len(), 1);

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;

use LibraryStore::Projection::{Probe, Rule};

use crate::Support::{
	Projection::Rule::Rule_Row::Fn as Rule_Row,
	Shared::Scratch::Fn as Scratch,
};
