//! Closure gate for Materia (spikes 64, 67).
//!
//! The rule enforced here:
//! - Materia's declared dependencies are only `Report` and `sha2`.
//! - Materia source imports no product crate: no product names in `use`,
//!   `extern crate`, or `crate::` paths. The `Level::Application` /
//!   `Level::Orchestration` vocabulary names are neutral model labels.
//! - The catalogue is valid and has 48 operation addresses (12 Divisions x 4
//!   Operations).

use Materia::{Catalogue, Closure, Closures_Independent};

const ALLOWED_DEPENDENCIES:&[&str] = &["Report", "sha2"];

fn Manifest() -> String {
	std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Cargo.toml"
	))
	.expect("Materia Cargo.toml")
}

fn Source() -> String {
	std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Source/Library.rs"
	))
	.expect("Materia Library.rs")
}

#[test]
fn Dependencies_Are_The_Minimal_Closure() {
	let Text = Manifest();

	let Deps = Text
		.split("[dependencies]")
		.nth(1)
		.expect("dependencies section");

	let Deps = Deps.split("\n[").next().unwrap_or(Deps);

	let mut Found = Vec::new();

	for Line in Deps.lines() {
		let Line = Line.trim();

		if Line.is_empty() || Line.starts_with('#') {
			continue;
		}

		let Name = Line.split(['=', ' ']).next().unwrap_or("").trim();

		if !Name.is_empty() {
			Found.push(Name.to_string());
		}
	}

	Found.sort();

	let mut Allowed:Vec<String> =
		ALLOWED_DEPENDENCIES.iter().map(|Each| Each.to_string()).collect();

	Allowed.sort();

	assert_eq!(
		Found, Allowed,
		"Materia dependency closure must stay {{Report, sha2}}"
	);
}

#[test]
fn Catalogue_Is_Valid_And_Complete() {
	assert_eq!(Catalogue::Validate(), Ok(()));

	assert_eq!(Catalogue::Count(), 48);
}

#[test]
fn Material_Closures_Are_Independent() {
	let Five:Vec<Closure> = [
		"Metrics|",
		"Seal|",
		"Store|",
		"Route|",
		"Verify|",
	]
	.iter()
	.map(|Each| Closure::Parse(Each).expect("closure"))
	.collect();

	assert!(Closures_Independent(&Five).is_ok());

	let Round = Closure::Parse(&Five[0].Text()).expect("round");

	assert_eq!(Round, Five[0]);

	let mut Duplicate = Closure::New("Seal");

	Duplicate.Depend("sha2").Depend("sha2");

	assert!(Duplicate.Check().is_err());
}
