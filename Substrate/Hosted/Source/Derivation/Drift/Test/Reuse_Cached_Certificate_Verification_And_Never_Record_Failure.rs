//! # Hosted::Derivation::Drift::Test::Reuse_Cached_Certificate_Verification_And_Never_Record_Failure: reuse a cached passing certificate verification and never record a failure

#[test]
fn Fn() {
	let Root = Scratch("cached-certificate");

	std::fs::write(Root.join("Input.txt"), "one\n").expect("write input");

	let Row = DigestRow::From_File(&Root, "Input.txt").expect("input row");

	let Input_Key =
		crate::Derivation::Key::Of(&[b"drift-cache-test".as_slice()]);

	let Key = crate::Derivation::Machine::Fold_Key(&Input_Key, &[]);

	let Fresh = Certificate {
		Schema: crate::Certificate::Schema.to_string(),

		Machine: crate::Derivation::MachineVersion.to_string(),

		Domain: String::from("Maintain.Test"),

		Generator: String::from("Maintain Test"),

		Version: String::from("test/1"),

		Input: Input_Key,

		Key,

		Dependencies: Vec::new(),

		Stages: Vec::new(),

		Inputs: vec![Row],

		Outputs: Vec::new(),

		Findings: Vec::new(),

		Invariants: Vec::new(),

		Regen: String::from("Maintain Test"),

		Policy: String::from("CheckedIn"),

		Metadata: Default::default(),
	};

	let Text =
		crate::Certificate::JSON(&Fresh).expect("render certificate");

	std::fs::write(Root.join("Cert.json"), &Text)
		.expect("write certificate");

	let Generator = Generator::New(
		"Maintain Test",
		"test/1",
		"Maintain.Test",
		"Maintain Test",
	);

	let Resolve =
		|_: &DigestRow,

		 _: &Path|
		 -> Option<Result<(String, u64), String>> { None };

	let Cache = Memory_Cache::New();

	let Check = || {
		Verify_Certificate_Cached(
			&Root,
			"Cert.json",
			&Fresh,
			&Generator,
			Resolve,
			&Cache,
		)
	};

	assert!(Check().is_empty());

	assert_eq!(Cache.Count(), 1);

	assert!(Check().is_empty());

	assert_eq!(Cache.Count(), 1);

	// A changed input row misses and never records a failing outcome.
	std::fs::write(Root.join("Input.txt"), "changed\n")
		.expect("change input");

	assert!(!Check().is_empty());

	assert_eq!(Cache.Count(), 1);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::Path;

use crate::{
	Certificate::DigestRow,
	Derivation::Certificate,
	Provenance::Emit::Generator,
};

use super::{Memory_Cache::Struct as Memory_Cache, Scratch::Fn as Scratch};
use super::super::Certificate::Verify_Certificate_Cached::Fn as Verify_Certificate_Cached;
