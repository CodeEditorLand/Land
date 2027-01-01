//! # Factory::Test::Expand::Tree::Tree_Out_Expands_Authored_Tree_And_Writes_Report: tree expansion
//!
//! ## Contract
//!
//! - `Tree::Out::Fn` expands and mirrors every file, writes `Report.tsv`, is
//!   idempotent on a second pass and refuses a missing authored directory.

#[test]
fn Fn() {

	let Root = Temp_Root("Tree");

	let Authored = Root.join("Authored");

	let Out = Root.join("Out");

	fs::create_dir_all(Authored.join("Source")).expect("source dir");

	fs::create_dir_all(Authored.join("Assets")).expect("assets dir");

	let Library_Source = r#"//! doc
#![allow(dead_code)]
pub fn f(Param:&serde_json::Value) -> &str {
	T!(Param |> Key("value") |> Texted |> Or("fallback"))
}
"#;

	let Consumer_Source = r#"pub fn Twice_Of() -> i32 { V!(Twice(3)) }
pub fn Fallback() -> i32 { T!(Or(None, 7)) }
"#;

	let Asset_Bytes = b"raw asset\n";

	fs::write(
		Authored.join("Cargo.toml"),

		"[package]\nname = \"Probe\"\nversion = \"0.0.0\"\n",
	)
	.expect("cargo");

	fs::write(Authored.join("Library.rs"), Library_Source).expect("library");

	fs::write(Authored.join("Consumer.rs"), Consumer_Source).expect("consumer");

	fs::write(
		Authored.join("Source/Template.rs"),

		r#"use Lexeme::L;
L! {
	local V
	shape Twice(Value) = quote { (#Value) * 2 };
}
pub(crate) use V;
"#,
	)
	.expect("template");

	fs::write(Authored.join("Assets/Data.txt"), Asset_Bytes).expect("asset");

	let Summary =
		Tree::Out::Fn(&Authored, &Out, &["Library.rs"]).expect("tree expands");

	assert_eq!(Summary.Authored, 5, "{Summary:?}");

	assert_eq!(Summary.Changed, 5, "{Summary:?}");

	assert_eq!(Summary.Manifest.Len(), 3);

	assert!(!Summary.Manifest.Is_Empty());

	Summary.Manifest.Check().expect("manifest checks");

	for Relative in
		["Library.rs", "Consumer.rs", "Source/Template.rs", "Assets/Data.txt"]
	{
		assert!(Out.join(Relative).is_file(), "missing {Relative}");
	}

	let Library_Out =
		fs::read_to_string(Out.join("Library.rs")).expect("library out");

	assert!(!Library_Out.contains("T!("), "{Library_Out}");

	assert!(Has(&Library_Out, ".get(\"value\")"), "{Library_Out}");

	assert!(Has(&Library_Out, ".unwrap_or(\"fallback\")"), "{Library_Out}");

	let Consumer_Out =
		fs::read_to_string(Out.join("Consumer.rs")).expect("consumer out");

	assert!(!Consumer_Out.contains("V!("), "{Consumer_Out}");

	assert!(!Consumer_Out.contains("T!("), "{Consumer_Out}");

	assert!(Has(&Consumer_Out, "(3) * 2"), "{Consumer_Out}");

	assert!(Has(&Consumer_Out, "(None).unwrap_or(7)"), "{Consumer_Out}");

	let Template_Out = fs::read_to_string(Out.join("Source/Template.rs"))
		.expect("template out");

	assert!(!Template_Out.is_empty());

	assert!(!Template_Out.contains("V!("), "{Template_Out}");

	assert_eq!(
		fs::read(Out.join("Assets/Data.txt")).expect("asset out"),

		Asset_Bytes
	);

	let Report_Path = Out.join("Report.tsv");

	assert!(Report_Path.is_file(), "Report.tsv missing");

	let Report_Text = fs::read_to_string(&Report_Path).expect("report text");

	assert_eq!(Report_Text, Summary.Manifest.Text());

	let Parsed =
		Report::Manifest::ReportManifest::Parse(&Report_Text).expect("report parses");

	assert_eq!(Parsed, Summary.Manifest);

	assert_eq!(Parsed.Len(), 3);

	assert_eq!(
		Report::Manifest::ReportManifest::Read(&Report_Path).expect("report reads"),

		Summary.Manifest
	);

	let Theres:Vec<String> =
		Parsed.Entries.iter().map(|Each| Each.There.clone()).collect();

	assert_eq!(
		Theres,

		vec![
			String::from("Consumer.rs"),

			String::from("Library.rs"),

			String::from("Source/Template.rs")
		]
	);

	for Each in &Parsed.Entries {
		assert_eq!(Each.Word, Word::Expanded);

		assert_eq!(Each.Shape, "file");

		assert_eq!(Each.ID, 0);

		assert_eq!(Each.Origin, "authored");

		assert!(!Each.Here.is_empty(), "{Each:?}");

		assert!(Hex64(&Each.Input), "{Each:?}");

		assert!(Hex64(&Each.Output), "{Each:?}");
	}

	let Consumer_Record = Parsed
		.Entries
		.iter()
		.find(|Each| Each.There == "Consumer.rs")
		.expect("consumer record");

	assert_ne!(Consumer_Record.Input, Consumer_Record.Output);

	assert_eq!(Consumer_Record.Input, Report::DigestOf::Fn(Consumer_Source));

	assert_eq!(Consumer_Record.Output, Report::DigestOf::Fn(&Consumer_Out));

	let Library_Record = Parsed
		.Entries
		.iter()
		.find(|Each| Each.There == "Library.rs")
		.expect("library record");

	assert_ne!(Library_Record.Input, Library_Record.Output);

	assert_eq!(Library_Record.Input, Report::DigestOf::Fn(Library_Source));

	// A second pass writes nothing new and reproduces the same manifest.
	let Second =
		Tree::Out::Fn(&Authored, &Out, &["Library.rs"]).expect("second pass");

	assert_eq!(Second.Authored, 5);

	assert_eq!(Second.Changed, 0);

	assert_eq!(Second.Manifest, Summary.Manifest);

	assert_eq!(
		fs::read_to_string(&Report_Path).expect("report text again"),

		Report_Text
	);

	// A missing authored directory refuses with its path.
	let Missing = Root.join("Absent");

	let Why = Tree::Out::Fn(&Missing, &Root.join("Out2"), &[])
		.expect_err("missing authored tree must refuse");

	assert!(Why.contains("Absent"), "{Why}");

	let _ = fs::remove_dir_all(&Root);
}

use std::fs;

use Evidential::Record::Word::Enum::RecordWord as Word;

use Factory::{Report, Tree};

use crate::Support::{
	Has::Fn as Has,
	Hex64::Fn as Hex64,
	TempRoot::Fn as Temp_Root,
};
