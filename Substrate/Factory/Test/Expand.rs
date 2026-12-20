//! # Factory expansion tests: report, provider, expand, tree and global cache
//!
//! ## Contract
//!
//! - Tests MUST cover `Report`, `Provider`, `Expand::Fn`/`With`, `Tree::Out`
//!   and `Global`: record round-trip, malformed refusal, Connective digest
//!   delegation, provider defaults/errors, mirrored tree plus `Report.tsv`, and
//!   once-per-thread table.
//! - `Test/Library.rs` MUST pin token output; these pin surrounding contracts.
//!
//! ## Limits
//!
//! - Integration coverage only; no production code.
//! - Records render and parse byte for byte.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	fs,
	path::{Path, PathBuf},
	rc::Rc,
};

use Factory::{
	Provider::{Empty, Provider},
	Report,
	Tree,
};
use Lexical::{
	Piece::{Leaf, Piece},
	Table::Table,
};

/// Provider with one flag, one failing key and one watched path.
struct Flags;

impl Provider for Flags {
	fn Resolve(&self, Key:&str) -> Result<Option<Vec<Piece>>, String> {
		match Key {
			"enabled" => Ok(Some(vec![Piece::Leaf(Leaf::Ident("true"))])),

			"boom" => Err(String::from("boom: provider offline")),

			_ => Ok(None),
		}
	}

	fn Watch(&self) -> Vec<String> { vec![String::from("Feature.txt")] }
}

/// Provider that overrides nothing, exercising the trait defaults.
struct Defaults;

impl Provider for Defaults {}

fn Compact(Text:&str) -> String {
	Text.chars().filter(|Each| !Each.is_whitespace()).collect()
}

fn Has(Out:&str, Needle:&str) -> bool {
	Compact(Out).contains(&Compact(Needle))
}

fn Hex64(Value:&str) -> bool {
	Value.len() == 64
		&& Value
			.chars()
			.all(|Each| Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase())
}

fn Temp_Root(Name:&str) -> PathBuf {
	let Root = std::env::temp_dir()
		.join(format!("FactoryExpand-{Name}-{}", std::process::id()));

	let _ = fs::remove_dir_all(&Root);

	fs::create_dir_all(&Root).expect("temp root");

	Root
}

fn Shape_Rows(Table:&Table) -> Vec<(u16, String)> {
	Table.Shape.iter().map(|Each| (Each.ID, Each.Name.clone())).collect()
}

#[test]
fn report_record_round_trips_and_refuses_malformed_lines() {
	let One = Report::Record::New(
		Evidential::Word::Expanded,
		"Texted",
		3,
		"Source/Library.rs:1:1",
		"Out/Library.rs:1:1",
		"Provider",
		"in",
		"out",
	);

	One.Check().expect("complete record checks");

	let Text = One.Text();

	let Parts:Vec<&str> = Text.split('\t').collect();

	assert_eq!(Parts.len(), 8, "{Text}");

	assert_eq!(Parts[0], "expanded");
	assert_eq!(Parts[1], "Texted");
	assert_eq!(Parts[2], "3");
	assert_eq!(Parts[3], "Source/Library.rs:1:1");
	assert_eq!(Parts[4], "Out/Library.rs:1:1");
	assert_eq!(Parts[5], "Provider");
	assert_eq!(Parts[6], "in");
	assert_eq!(Parts[7], "out");

	assert_eq!(Report::Record::Parse(&Text), Some(One.clone()));
	assert_eq!(One.Text(), Text);

	// Wrong field count.
	assert_eq!(Report::Record::Parse(""), None);
	assert_eq!(
		Report::Record::Parse("expanded\tTexted\t3\there\tthere\torigin\tin"),
		None
	);
	assert_eq!(
		Report::Record::Parse(
			"expanded\tTexted\t3\there\tthere\torigin\tin\tout\textra"
		),
		None
	);

	// Unknown word and non-numeric or overflowing ID.
	assert_eq!(
		Report::Record::Parse("bogus\tTexted\t3\there\tthere\torigin\tin\tout"),
		None
	);
	assert_eq!(
		Report::Record::Parse(
			"expanded\tTexted\tx\there\tthere\torigin\tin\tout"
		),
		None
	);
	assert_eq!(
		Report::Record::Parse(
			"expanded\tTexted\t70000\there\tthere\torigin\tin\tout"
		),
		None
	);

	// A record that fails `Check` is not parsed back.
	assert_eq!(
		Report::Record::Parse("expanded\t\t3\there\tthere\torigin\tin\tout"),
		None
	);
	assert_eq!(
		Report::Record::Parse("expanded\tTexted\t3\t\tthere\torigin\tin\tout"),
		None
	);

	let No_Shape = Report::Record::New(
		Evidential::Word::Expanded,
		"",
		0,
		"Here.rs:1:1",
		"",
		"",
		"in",
		"out",
	);

	let Why = No_Shape.Check().expect_err("empty shape must refuse");
	assert!(Why.contains("no shape name"), "{Why}");

	let No_Here = Report::Record::New(
		Evidential::Word::Expanded,
		"Shape",
		0,
		"",
		"",
		"",
		"in",
		"out",
	);

	let Why = No_Here.Check().expect_err("empty call site must refuse");
	assert!(Why.contains("no call-site path"), "{Why}");
	assert!(Why.contains("Shape"), "{Why}");
}

#[test]
fn report_record_folds_tabs_and_newlines_to_one_line() {
	let Dirty = Report::Record::New(
		Evidential::Word::Expanded,
		"Shape\tName",
		0,
		"Here\nPath",
		"There\tSite",
		"Origin",
		"in",
		"out",
	);

	let Text = Dirty.Text();

	assert_eq!(Text.lines().count(), 1, "{Text}");

	let Parsed = Report::Record::Parse(&Text).expect("folded line parses");

	assert_eq!(Parsed.Shape, "Shape Name");
	assert_eq!(Parsed.Here, "Here Path");
	assert_eq!(Parsed.There, "There Site");
	assert_eq!(Parsed.Word, Evidential::Word::Expanded);
}

#[test]
fn manifest_text_parse_digest_round_trip_and_refusal() {
	let Empty_Manifest = Report::Manifest::New();

	assert_eq!(Empty_Manifest.Len(), 0);
	assert!(Empty_Manifest.Is_Empty());
	assert_eq!(Empty_Manifest.Text(), "");
	assert_eq!(Empty_Manifest.Digest(), Report::Digest_Of(""));
	assert!(Empty_Manifest.Check().is_ok());

	let mut Manifest = Report::Manifest::New();

	Manifest.Push(Report::Record::New(
		Evidential::Word::Expanded,
		"Texted",
		3,
		"Source/Library.rs:1:1",
		"Target/Out.rs:1:1",
		"Provider",
		"in",
		"out",
	));

	Manifest.Push(Report::Record::New(
		Evidential::Word::Shape,
		"Or",
		0,
		"Source/Library.rs:9:5",
		"",
		"authored",
		"digest-in",
		"digest-out",
	));

	assert_eq!(Manifest.Len(), 2);
	assert!(!Manifest.Is_Empty());
	Manifest.Check().expect("manifest checks");

	let Text = Manifest.Text();

	assert!(Text.ends_with('\n'), "{Text:?}");
	assert_eq!(Text.lines().count(), 2, "{Text}");

	let Parsed = Report::Manifest::Parse(&Text).expect("manifest parses");

	assert_eq!(Parsed, Manifest);
	assert_eq!(Parsed.Text(), Text);
	assert_eq!(Parsed.Digest(), Report::Digest_Of(&Text));
	assert_eq!(Parsed.Digest(), Manifest.Digest());

	// Blank lines are ignored; the parsed manifest is unchanged.
	let Padded = format!("\n{Text}\n\n");

	assert_eq!(
		Report::Manifest::Parse(&Padded).expect("blank lines"),
		Manifest
	);

	// Malformed line in the middle refuses and names the line.
	let Broken = format!("{Text}not\ta\trecord\n");

	let Why = Report::Manifest::Parse(&Broken)
		.expect_err("malformed line must refuse");

	assert!(Why.contains("malformed expansion record"), "{Why}");
	assert!(Why.contains("not\ta\trecord"), "{Why}");

	assert!(Report::Manifest::Parse("bad\tline").is_err());

	// A different manifest renders a different digest.
	let mut Other = Report::Manifest::New();

	Other.Push(Report::Record::New(
		Evidential::Word::Expanded,
		"Texted",
		3,
		"Source/Library.rs:1:1",
		"Target/Out.rs:1:1",
		"Provider",
		"in",
		"changed",
	));

	assert_ne!(Other.Digest(), Manifest.Digest());
}

#[test]
fn manifest_write_and_read_round_trip() {
	let Root = Temp_Root("Manifest");

	let mut Manifest = Report::Manifest::New();

	Manifest.Push(Report::Record::New(
		Evidential::Word::Expanded,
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

	let Read = Report::Manifest::Read(&Path).expect("read manifest");

	assert_eq!(Read, Manifest);

	assert_eq!(Read.Digest(), Manifest.Digest());

	let Missing = Root.join("Nested/Absent.tsv");

	let Why =
		Report::Manifest::Read(&Missing).expect_err("missing manifest refuses");

	assert!(Why.contains("cannot read"), "{Why}");

	let _ = fs::remove_dir_all(&Root);
}

#[test]
fn digest_of_delegates_to_backplane() {
	assert_eq!(
		Report::Digest_Of("abc"),
		Compositional::Graph::Digest_Of("abc")
	);
	assert_eq!(Report::Digest_Of(""), Compositional::Graph::Digest_Of(""));

	assert_eq!(
		Report::Digest_Of("abc"),
		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	);

	assert_eq!(
		Report::Digest_Of(""),
		"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
	);

	assert!(Hex64(&Report::Digest_Of("abc")));

	assert_ne!(Report::Digest_Of("abc"), Report::Digest_Of("abd"));
}

#[test]
fn provider_defaults_empty_and_bind_surface() {
	let Default = Defaults;

	assert!(matches!(Default.Resolve("anything"), Ok(None)));
	assert!(Default.Watch().is_empty());

	let Nothing = Empty;

	assert!(matches!(Nothing.Resolve("enabled"), Ok(None)));
	assert!(Nothing.Watch().is_empty());

	assert_eq!(Flags.Watch(), vec![String::from("Feature.txt")]);
	assert!(matches!(Flags.Resolve("other"), Ok(None)));

	let Out = Factory::Expand::With(
		r#"fn f() -> bool { T!(Bind("enabled")) }"#,
		&[],
		"probe.rs",
		&Flags,
	)
	.expect("provider bind expands");

	assert!(!Out.contains("T!("), "{Out}");
	assert!(Has(&Out, "true"), "{Out}");

	let Why = Factory::Expand::With(
		r#"fn f() -> bool { T!(Bind("absent")) }"#,
		&[],
		"probe.rs",
		&Flags,
	)
	.expect_err("unknown key must refuse");

	assert!(Why.contains("no provider value"), "{Why}");
	assert!(Why.contains("absent"), "{Why}");
	assert!(Why.contains("probe.rs"), "{Why}");

	let Why = Factory::Expand::With(
		r#"fn f() -> bool { T!(Bind("boom")) }"#,
		&[],
		"probe.rs",
		&Flags,
	)
	.expect_err("provider error must surface");

	assert!(Why.contains("provider offline"), "{Why}");
	assert!(Why.contains("probe.rs"), "{Why}");

	let Why = Factory::Expand::With(
		r#"fn f() -> bool { T!(Bind(enabled)) }"#,
		&[],
		"probe.rs",
		&Flags,
	)
	.expect_err("malformed bind must refuse");

	assert!(Why.contains("string literal"), "{Why}");
}

#[test]
fn expand_fn_simple_sources_and_refusals() {
	// Plain Rust with no lexeme call passes through unchanged in meaning.
	let Plain = Factory::Expand::Fn(
		"pub fn Add(A:i32, B:i32) -> i32 { A + B }",
		&[],
		"probe.rs",
	)
	.expect("plain source expands");

	assert!(Has(&Plain, "A + B"), "{Plain}");

	// Empty source is accepted and stays empty.
	let Empty_Source =
		Factory::Expand::Fn("", &[], "probe.rs").expect("empty source");
	assert!(Empty_Source.trim().is_empty(), "{Empty_Source:?}");

	// A global lexeme call expands.
	let Out = Factory::Expand::Fn(
		r#"fn f(P:&serde_json::Value) { let _ = T!(Or(P, "x")); }"#,
		&[],
		"probe.rs",
	)
	.expect("global lexeme expands");

	assert!(!Out.contains("T!("), "{Out}");
	assert!(Has(&Out, ".unwrap_or(\"x\")"), "{Out}");

	// A qualified lexeme path expands too.
	let Qualified = Factory::Expand::Fn(
		"fn f() -> i32 { Lexeme::T!(Or(Some(1), 0)) }",
		&[],
		"probe.rs",
	)
	.expect("qualified lexeme expands");

	assert!(!Qualified.contains("T!("), "{Qualified}");
	assert!(Has(&Qualified, "(Some(1)).unwrap_or(0)"), "{Qualified}");

	// An unknown local macro name with no table loaded is not a lexeme call:
	// it is left untouched rather than mis-expanded.
	let Unloaded =
		Factory::Expand::Fn("fn f() { V!(Twice(2)); }", &[], "probe.rs")
			.expect("unloaded local macro passes through");

	assert!(Has(&Unloaded, "V!(Twice(2))"), "{Unloaded}");

	// A loaded local lexeme expands; an unknown shape inside it refuses by name
	// with the authored path.
	let Local = Factory::Local::Fn(
		r#"use Lexeme::L;
L! {
	local V
	shape Twice(Value) = quote { (#Value) * 2 };
}"#,
	)
	.expect("local lexemes");

	let Local_Out = Factory::Expand::Fn(
		"fn f() { let _ = V!(Twice(2)); }",
		&Local,
		"probe.rs",
	)
	.expect("local lexeme expands");

	assert!(!Local_Out.contains("V!("), "{Local_Out}");
	assert!(Has(&Local_Out, "(2) * 2"), "{Local_Out}");

	let Why = Factory::Expand::Fn(
		"fn f() { let _ = V!(Missing(1)); }",
		&Local,
		"probe.rs",
	)
	.expect_err("unknown shape must refuse");

	assert!(Why.contains("probe.rs"), "{Why}");
	assert!(Why.contains("unknown shape"), "{Why}");
	assert!(Why.contains("Missing"), "{Why}");

	// An unknown global shape refuses with the path, the call name and the
	// shape name.
	let Why =
		Factory::Expand::Fn("fn f() { let _ = T!(Nope(1)); }", &[], "probe.rs")
			.expect_err("unknown global shape must refuse");

	assert!(Why.contains("probe.rs"), "{Why}");
	assert!(Why.contains("unknown shape"), "{Why}");
	assert!(Why.contains("Nope"), "{Why}");

	// Source that cannot be lexed is refused with the path.
	let Why = Factory::Expand::Fn("fn f() { T!(", &[], "probe.rs")
		.expect_err("unlexable source must refuse");

	assert!(Why.contains("probe.rs"), "{Why}");
	assert!(Why.contains("lex error"), "{Why}");
}

#[test]
fn tree_out_expands_authored_tree_and_writes_report() {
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

	let Template_Source = r#"use Lexeme::L;
L! {
	local V
	shape Twice(Value) = quote { (#Value) * 2 };
}
pub(crate) use V;
"#;

	let Asset_Bytes = b"raw asset\n";

	fs::write(
		Authored.join("Cargo.toml"),
		"[package]\nname = \"Probe\"\nversion = \"0.0.0\"\n",
	)
	.expect("cargo");

	fs::write(Authored.join("Library.rs"), Library_Source).expect("library");

	fs::write(Authored.join("Consumer.rs"), Consumer_Source).expect("consumer");

	fs::write(Authored.join("Source/Template.rs"), Template_Source)
		.expect("template");

	fs::write(Authored.join("Assets/Data.txt"), Asset_Bytes).expect("asset");

	let Summary =
		Tree::Out(&Authored, &Out, &["Library.rs"]).expect("tree expands");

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

	let Parsed = Report::Manifest::Parse(&Report_Text).expect("report parses");

	assert_eq!(Parsed, Summary.Manifest);
	assert_eq!(Parsed.Len(), 3);

	let Read = Report::Manifest::Read(&Report_Path).expect("report reads");

	assert_eq!(Read, Summary.Manifest);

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
		assert_eq!(Each.Word, Evidential::Word::Expanded);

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

	assert_eq!(Consumer_Record.Input, Report::Digest_Of(Consumer_Source));

	assert_eq!(Consumer_Record.Output, Report::Digest_Of(&Consumer_Out));

	let Library_Record = Parsed
		.Entries
		.iter()
		.find(|Each| Each.There == "Library.rs")
		.expect("library record");

	assert_ne!(Library_Record.Input, Library_Record.Output);

	assert_eq!(Library_Record.Input, Report::Digest_Of(Library_Source));

	// A second pass writes nothing new and reproduces the same manifest.
	let Second =
		Tree::Out(&Authored, &Out, &["Library.rs"]).expect("second pass");

	assert_eq!(Second.Authored, 5);

	assert_eq!(Second.Changed, 0);

	assert_eq!(Second.Manifest, Summary.Manifest);

	assert_eq!(
		fs::read_to_string(&Report_Path).expect("report text again"),

		Report_Text
	);

	// A missing authored directory refuses with its path.
	let Missing = Root.join("Absent");

	let Why = Tree::Out(&Missing, &Root.join("Out2"), &[])
		.expect_err("missing authored tree must refuse");

	assert!(Why.contains("Absent"), "{Why}");

	let _ = fs::remove_dir_all(&Root);
}

#[test]
fn tree_out_with_provider_resolves_and_refuses_bind() {

	let Root = Temp_Root("TreeProvider");

	let Authored = Root.join("Authored");

	let Out = Root.join("Out");

	fs::create_dir_all(&Authored).expect("authored dir");

	fs::write(
		Authored.join("Library.rs"),

		"pub fn Enabled() -> bool { T!(Bind(\"enabled\")) }\n",
	)
	.expect("library");

	let Summary = Tree::Out_With(&Authored, &Out, &["Library.rs"], &Flags)
		.expect("provider tree expands");

	assert_eq!(Summary.Authored, 1);

	assert_eq!(Summary.Changed, 1);

	assert_eq!(Summary.Manifest.Len(), 1);

	let Generated =
		fs::read_to_string(Out.join("Library.rs")).expect("generated");

	assert!(!Generated.contains("T!("), "{Generated}");

	assert!(Has(&Generated, "true"), "{Generated}");

	let Why = Tree::Out(&Authored, &Root.join("OutEmpty"), &["Library.rs"])
		.expect_err("empty provider must refuse bind");

	assert!(Why.contains("no provider value"), "{Why}");

	assert!(Why.contains("enabled"), "{Why}");

	assert!(Why.contains("Library.rs"), "{Why}");

	let _ = fs::remove_dir_all(&Root);
}

#[test]
fn global_fn_caches_and_compiles_the_shared_lexicon() {

	Factory::Global::Clear();

	let First = Factory::Global::Fn().expect("global lexicon compiles");

	let Second = Factory::Global::Fn().expect("cached lexicon");

	assert!(
		Rc::ptr_eq(&First, &Second),

		"second call must reuse the cached table"
	);

	let Expected = Shape_Rows(&First);

	assert!(!Expected.is_empty());

	assert!(Expected.iter().any(|(_, Name)| Name == "Texted"));

	assert!(Expected.iter().any(|(_, Name)| Name == "Or"));

	// Compile is uncached, deterministic and matches the cached table's rows.
	let Compiled = Factory::Global::Compile().expect("compile shared lexicon");

	assert_eq!(Shape_Rows(&Compiled), Expected);

	let Compiled_Again = Factory::Global::Compile().expect("compile again");

	assert_eq!(Shape_Rows(&Compiled_Again), Expected);

	// Clear drops the cache: the next Fn compiles a fresh table with the same
	// shape rows.
	Factory::Global::Clear();

	let Third = Factory::Global::Fn().expect("recompiled lexicon");

	assert!(!Rc::ptr_eq(&First, &Third), "Clear must drop the cached table");

	assert_eq!(Shape_Rows(&Third), Expected);

	// The cache is thread-local: another thread compiles and caches its own.
	let Handle = std::thread::spawn(move || {
		Factory::Global::Clear();

		let A = Factory::Global::Fn().expect("thread lexicon");

		let B = Factory::Global::Fn().expect("thread cached lexicon");

		assert!(Rc::ptr_eq(&A, &B));

		Shape_Rows(&A) == Expected
	});

	assert!(Handle.join().expect("thread joined"));
}
