//! # Factory::Test::Expand::Report::Manifest_Write_And_Read_Round_Trip: manifest file round-trip
//!
//! ## Contract
//!
//! - `Manifest::Write` creates parent directories and `Manifest::Read` returns
//!   the same manifest; a missing manifest refuses naming the read failure.

#[test]
fn Fn() {

	let Root = Temp_Root("Manifest");

	let mut Manifest = Report::Manifest::ReportManifest::New();

	Manifest.Push(Report::Record::New::Fn(
		Word::Expanded,

		"file",

		0,

		"Authored/Library.rs",

		"Library.rs",

		"authored",

		"in",

		"out",
	));

	let Path = Root.join("Nested/Report.tsv");

	Manifest.Write(&Path).expect("write manifest");

	assert!(Path.is_file());

	assert_eq!(fs::read_to_string(&Path).expect("read text"), Manifest.Text());

	let Read = Report::Manifest::ReportManifest::Read(&Path).expect("read manifest");

	assert_eq!(Read, Manifest);

	assert_eq!(Read.Digest(), Manifest.Digest());

	let Missing = Root.join("Nested/Absent.tsv");

	let Why = Report::Manifest::ReportManifest::Read(&Missing)
		.expect_err("missing manifest refuses");

	assert!(Why.contains("cannot read"), "{Why}");

	let _ = fs::remove_dir_all(&Root);
}

use std::fs;

use Evidential::Record::Word::Enum::RecordWord as Word;

use Factory::Report;

use crate::Support::TempRoot::Fn as Temp_Root;
