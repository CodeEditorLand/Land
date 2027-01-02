//! # Projective::Test::File::Write_Refuses_Empty_File_Name_Without_Creating_Model: `Write::Fn` MUST refuse an empty file name without creating a directory
//!
//! ## Contract
//!
//! - `Write::Fn` MUST refuse an empty file name without creating a directory.
//!
//! ## Limits
//!
//! - One empty-name refusal only.

#[test]
fn Fn() {
	let Scratch = Scratch::New("empty");

	let Failure = Write(Scratch.Path(), "", "text")
		.expect_err("empty file name must be refused");

	assert!(Failure.contains("file name"), "names the reason: {Failure}");

	assert!(
		!Scratch.Path().join("Model").exists(),
		"an empty name must not create the model directory"
	);
}

use Projective::File::Write::Fn as Write;

use super::Scratch::FileScratch as Scratch;
