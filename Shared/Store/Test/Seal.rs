//! Seal helpers: the digest convention, required fields, closed sets,
//! self-sealing check and the row-exists lookup.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::Path;

use Store::{Mechanism, Seal};

#[test]
fn Digest_Joins_The_Parts_With_A_Pipe() {
	assert_eq!(
		Seal::Digest(&["a", "b", "c"]),
		Store::Model::Digest_Of("a|b|c")
	);
}

#[test]
fn Require_Names_The_Missing_Field() {
	assert!(Seal::Require("a rule", &[("Id", "r"), ("Target", "t")]).is_ok());

	let Error = Seal::Require("a rule", &[("Id", "r"), ("Target", "")])
		.expect_err("an empty field refuses");

	assert_eq!(Error, "a rule needs a Target");
}

#[test]
fn One_Of_Refuses_A_Value_Outside_The_Set() {
	assert!(Seal::One_Of("rule", "R", "kind", "Not", &["Not", "All"]).is_ok());

	let Error = Seal::One_Of("rule", "R", "kind", "Maybe", &["Not", "All"])
		.expect_err("an unknown value refuses");

	assert_eq!(Error, "rule `R` has unknown kind `Maybe`");
}

#[test]
fn Sealed_Compares_Stored_And_Computed() {
	assert!(Seal::Sealed("rule", "R", "abc", "abc").is_ok());

	let Error = Seal::Sealed("rule", "R", "abc", "def")
		.expect_err("a mismatched digest refuses");

	assert_eq!(Error, "rule `R` digest `abc` != computed `def`");
}

#[test]
fn Known_Reads_A_Written_Row_And_False_When_Absent() {
	assert!(!Seal::Known(
		Path::new(""),
		Store::Table::Mechanism,
		"registerChannel"
	));

	let At = std::env::temp_dir()
		.join(format!("store-seal-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	Mechanism::Write(&At, &Mechanism::Defaults()).expect("writes mechanisms");

	assert!(Seal::Known(&At, Store::Table::Mechanism, "registerChannel"));

	assert!(!Seal::Known(&At, Store::Table::Mechanism, "nowhere"));

	let _ = std::fs::remove_file(&At);
}
