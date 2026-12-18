//! S2Policy: validation, rail state lookup and the store round-trip.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::Path;

use Store::S2Policy;

mod Support;

use Support::Scratch;

#[test]
fn The_Default_Policies_Validate() {
	let Rows = S2Policy::Defaults();

	assert_eq!(Rows.len(), 3);

	for Each in &Rows {
		assert!(
			S2Policy::Validate(Path::new(""), Each).is_ok(),
			"policy `{}` validates",
			Each.Rail
		);

		assert_eq!(Each.State, "On");

		assert_eq!(Each.Cell, "1000000000000000");
	}
}

#[test]
fn State_Of_Finds_A_Rail_Or_Returns_None() {
	let Rows = S2Policy::Defaults();

	assert_eq!(
		S2Policy::State_Of(&Rows, "Rail/Capability.TauriIPC"),
		Some("On")
	);

	assert_eq!(S2Policy::State_Of(&Rows, "Rail/Unknown"), None);
}

#[test]
fn Bad_Cell_State_And_Digest_Are_Refused() {
	let mut Each = S2Policy::Defaults().remove(0);

	Each.Cell = String::from("not-a-cell");

	Each.Digest = S2Policy::Digest_For(&Each);

	assert!(S2Policy::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Policy::Defaults().remove(0);

	Each.State = String::from("Maybe");

	Each.Digest = S2Policy::Digest_For(&Each);

	assert!(S2Policy::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Policy::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2Policy::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Policies_Round_Trip_Through_The_Store() {
	let At = Scratch("s2-policy");

	S2Policy::Write(&At, &S2Policy::Defaults()).expect("writes policies");

	let Back = S2Policy::Read(&At).expect("reads policies");

	assert_eq!(Back.len(), 3);

	let _ = std::fs::remove_file(&At);
}
