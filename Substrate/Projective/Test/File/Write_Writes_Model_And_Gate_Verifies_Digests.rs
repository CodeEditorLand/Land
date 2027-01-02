//! # Projective::Test::File::Write_Writes_Model_And_Gate_Verifies_Digests: `Write::Fn` MUST write `<Dir>/Model/<File>` and skip rewriting when the file already has the same bytes
//!
//! ## Contract
//!
//! - `Write::Fn` MUST write `<Dir>/Model/<File>` and skip rewriting when the
//!   file already has the same bytes.
//! - `Gate::Fn` MUST accept a matching projection, refuse a missing one, and
//!   refuse a stale one naming both actual and expected digests.
//!
//! ## Limits
//!
//! - Writes only inside a per-test scratch directory under the system temp
//!   directory, removed on drop.

#[test]
fn Fn() {
	let Scratch = Scratch::New("gate");

	let Dir = Scratch.Path();

	let Text = "# Probe\n\nbody\n";

	let At = Write(Dir, "Probes.md", Text).expect("writes");

	assert_eq!(At, Dir.join("Model").join("Probes.md"));

	assert_eq!(std::fs::read_to_string(&At).expect("reads"), Text);

	assert_eq!(Write(Dir, "Probes.md", Text).expect("idempotent write"), At);

	assert_eq!(std::fs::read_to_string(&At).expect("reads"), Text);

	#[cfg(unix)]
	{
		let Original = std::fs::metadata(&At).expect("metadata").permissions();

		let mut Read_Only = Original.clone();

		Read_Only.set_mode(0o444);

		std::fs::set_permissions(&At, Read_Only).expect("set read-only");

		let Same = Write(Dir, "Probes.md", Text);

		std::fs::set_permissions(&At, Original).expect("restore permissions");

		assert!(Same.is_ok(), "unchanged bytes must skip the write: {Same:?}");

		use std::os::unix::fs::PermissionsExt;
	}

	let Changed = "# Probe\n\nother\n";

	Write(Dir, "Probes.md", Changed).expect("updates");

	assert_eq!(std::fs::read_to_string(&At).expect("reads"), Changed);

	Gate(Dir, "Probes.md", Changed).expect("gate passes");

	let Expected = "# Probe\n\nstale\n";

	let Failure = Gate(Dir, "Probes.md", Expected)
		.expect_err("stale projection must be refused");

	assert!(Failure.contains("stale"), "names stale: {Failure}");

	assert!(
		Failure.contains(&Digest_Of(Changed)),
		"names actual digest: {Failure}"
	);

	assert!(
		Failure.contains(&Digest_Of(Expected)),
		"names expected digest: {Failure}"
	);

	assert_ne!(
		Digest_Of(Changed),
		Digest_Of(Expected),
		"the two digests must differ"
	);

	let Failure = Gate(Dir, "Missing.md", Text)
		.expect_err("missing projection must be refused");

	assert!(Failure.contains("missing"), "names missing: {Failure}");

	assert!(
		!Dir.join("Model").join("Missing.md").exists(),
		"gate must not create a missing projection"
	);
}

use Projective::File::{
	Digest_Of::Fn as Digest_Of,
	Gate::Fn as Gate,
	Write::Fn as Write,
};

use super::Scratch::FileScratch as Scratch;
