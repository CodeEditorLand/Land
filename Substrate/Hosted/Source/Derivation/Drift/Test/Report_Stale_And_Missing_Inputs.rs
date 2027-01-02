//! # Hosted::Derivation::Drift::Test::Report_Stale_And_Missing_Inputs: report stale and missing inputs

#[test]
fn Fn() {
	let Root = Scratch("inputs");

	std::fs::write(Root.join("Input.txt"), "one\n").expect("write input");

	let Recorded =
		DigestRow::From_File(&Root, "Input.txt").expect("digest input");

	let Fresh = Verify_Inputs(&Root, &[Recorded.clone()], "Maintain Test");

	assert!(Fresh.is_empty(), "{Fresh:?}");

	std::fs::write(Root.join("Input.txt"), "two\n").expect("change input");

	let Stale = Verify_Inputs(&Root, &[Recorded], "Maintain Test");

	assert_eq!(Stale.len(), 1);

	assert_eq!(Stale[0].Kind, Kind::StaleInput);

	let Missing = DigestRow {
		Path: String::from("Absent.txt"),

		Kind: String::from("File"),

		SHA256: crate::Digest::Bytes::Fn(b"x"),

		Bytes: 1,

		Policy: String::new(),
	};

	let Gone = Verify_Inputs(&Root, &[Missing], "Maintain Test");

	assert_eq!(Gone.len(), 1);

	assert_eq!(Gone[0].Kind, Kind::MissingInput);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Certificate::DigestRow;

use super::Scratch::Fn as Scratch;
use super::super::Finding::Kind::Enum as Kind;
use super::super::Input::Verify_Inputs::Fn as Verify_Inputs;
