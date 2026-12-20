//! # Projective::Test::File: projection writes, gates and digests
//!
//! ## Contract
//!
//! - `Digest_Of` MUST return the lowercase SHA-256 hex of its text; `Hex` MUST
//!   return lowercase zero-padded hex.
//! - `Write` MUST refuse an empty file name without creating a directory and
//!   MUST write `<Dir>/Model/<File>`.
//! - `Write` MUST skip rewriting when the file already has the same bytes.
//! - `Gate` MUST accept a matching projection, refuse a missing one, and refuse
//!   a stale one naming both actual and expected digests.
//!
//! ## Limits
//!
//! - Writes only inside per-test scratch directories under the system temp
//!   directory, removed on drop; no store or repository files are touched.
//!
//! Because: projections are committed artifacts and their digest gate must
//! catch stale or missing bytes before they land.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::{Path, PathBuf};

struct Scratch {

	Root:PathBuf,
}

impl Scratch {

	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("ProjectiveFile-{}-{Name}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		Self { Root }
	}

	fn Path(&self) -> &Path { &self.Root }
}

impl Drop for Scratch {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

#[test]
fn Digest_And_Hex_Are_Lowercase_SHA256() {

	assert_eq!(
		Projective::File::Digest_Of(""),

		"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
	);

	assert_eq!(
		Projective::File::Digest_Of("abc"),

		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	);

	assert_eq!(Projective::File::Hex(&[]), "");

	assert_eq!(Projective::File::Hex(&[0x00, 0x0A, 0xFF]), "000aff");
}

#[test]
fn Write_Refuses_Empty_File_Name_Without_Creating_Model() {

	let Scratch = Scratch::New("empty");

	let Failure = Projective::File::Write(Scratch.Path(), "", "text")
		.expect_err("empty file name must be refused");

	assert!(Failure.contains("file name"), "names the reason: {Failure}");

	assert!(
		!Scratch.Path().join("Model").exists(),

		"an empty name must not create the model directory"
	);
}

#[test]
fn Write_Writes_Model_And_Gate_Verifies_Digests() {

	let Scratch = Scratch::New("gate");

	let Dir = Scratch.Path();

	let Text = "# Probe\n\nbody\n";

	let At = Projective::File::Write(Dir, "Probes.md", Text).expect("writes");

	assert_eq!(At, Dir.join("Model").join("Probes.md"));

	assert_eq!(std::fs::read_to_string(&At).expect("reads"), Text);

	let Again = Projective::File::Write(Dir, "Probes.md", Text)
		.expect("idempotent write");

	assert_eq!(Again, At);

	assert_eq!(std::fs::read_to_string(&At).expect("reads"), Text);

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		let Original = std::fs::metadata(&At).expect("metadata").permissions();

		let mut Read_Only = Original.clone();

		Read_Only.set_mode(0o444);

		std::fs::set_permissions(&At, Read_Only).expect("set read-only");

		let Same = Projective::File::Write(Dir, "Probes.md", Text);

		std::fs::set_permissions(&At, Original).expect("restore permissions");

		assert!(Same.is_ok(), "unchanged bytes must skip the write: {Same:?}");
	}

	let Changed = "# Probe\n\nother\n";

	Projective::File::Write(Dir, "Probes.md", Changed).expect("updates");

	assert_eq!(std::fs::read_to_string(&At).expect("reads"), Changed);

	Projective::File::Gate(Dir, "Probes.md", Changed).expect("gate passes");

	let Expected = "# Probe\n\nstale\n";

	let Failure = Projective::File::Gate(Dir, "Probes.md", Expected)
		.expect_err("stale projection must be refused");

	assert!(Failure.contains("stale"), "names stale: {Failure}");

	assert!(
		Failure.contains(&Projective::File::Digest_Of(Changed)),

		"names actual digest: {Failure}"
	);

	assert!(
		Failure.contains(&Projective::File::Digest_Of(Expected)),

		"names expected digest: {Failure}"
	);

	assert_ne!(
		Projective::File::Digest_Of(Changed),

		Projective::File::Digest_Of(Expected),

		"the two digests must differ"
	);

	let Failure = Projective::File::Gate(Dir, "Missing.md", Text)
		.expect_err("missing projection must be refused");

	assert!(Failure.contains("missing"), "names missing: {Failure}");

	assert!(
		!Dir.join("Model").join("Missing.md").exists(),

		"gate must not create a missing projection"
	);
}
