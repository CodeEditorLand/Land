//! # Evidential::Test::Round: word round-trips, cleaned lines and message rules
//!
//! ## Contract
//!
//! - Every `Word` MUST round-trip through `Name()`/`Parse()`.
//! - `Text(<Word>, <Fields>)` MUST render a tab-separated one-line record with
//!   cleaned fields; `Nested` MUST prefix a tab; `Refused` MUST render the
//!   `warn\t<Subject>\t<Word>\t<Detail>` form.
//! - `Clean(<Text>)` MUST collapse tabs, newlines and carriage returns to
//!   single spaces; `Join(<Kind>, <Fields>)` MUST join kind and fields with
//!   tabs.
//! - `Error_Line(<ID>, <Code>, <Subject>, <Detail>)` MUST render the
//!   `error\t<ID>\t<Code>\t<Subject>\t<Detail>` form.
//! - `Message::Check(<Text>)` MUST refuse empty text, multi-line text, a
//!   trailing period, an uppercase `FATAL:` prefix and `Cannot` phrasing
//!   (mechanism: `Result`).
//! - `Message::Code(<Code>)` MUST accept `Land.<Part>.<Part>` and MUST refuse a
//!   non-`Land` root or an empty segment (mechanism: `Result`).
//! - `Message::ID(<ID>)` MUST accept lowercase-hyphen identifiers and MUST
//!   refuse uppercase, underscore or leading-hyphen forms (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Covers only the listed message shapes and sample inputs; arbitrary prose
//!   is not classified.
//! - No store, file or network access.
//!
//! Because: diagnostic lines and message identifiers are parsed by other
//! tools, so their spelling rules are enforced at construction.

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

use Evidential::{Clean, Join, Message, Nested, Refused, Text, Word};

#[test]
fn Words_Round_Trip() {
	for Each in Word::All() {
		assert_eq!(Word::Parse(Each.Name()), Some(Each));
	}
}

#[test]
fn Records_Clean_Fields_Into_One_Line() {
	let Line = Text(Word::Done, &["subject", "one\ttwo"]);

	assert_eq!(Line, "done\tsubject\tone two");

	assert!(!Line.contains('\t') || Line.matches('\t').count() == 2);

	assert_eq!(Nested(Word::Note, &["detail"]), "\tnote\tdetail");

	assert_eq!(
		Refused("graph", Word::Fail, "bad\nedge"),
		"warn\tgraph\tfail\tbad edge"
	);

	assert_eq!(Clean("a\tb\nc\rd"), "a b c d");

	assert_eq!(Join("kind", &["a", "b"]), "kind	a	b");

	assert_eq!(
		Evidential::Error_Line("E42", "graph-cycle", "graph", "cycle in nodes"),
		"error	E42	graph-cycle	graph	cycle in nodes"
	);
}

#[test]
fn Message_Standard_Refuses_Drift() {
	assert!(Message::Check("the graph has a cycle").is_ok());

	assert!(Message::Check("").is_err());

	assert!(Message::Check("two\nlines").is_err());

	assert!(Message::Check("ends with a period.").is_err());

	assert!(Message::Check("FATAL: broke").is_err());

	assert!(Message::Check("Cannot read file.").is_err());

	assert!(Message::Code("Land.Maintain.Graph.Cycle").is_ok());

	assert!(Message::Code("Other.Maintain.Cycle").is_err());

	assert!(Message::Code("Land..Cycle").is_err());

	assert!(Message::ID("graph-cycle").is_ok());

	assert!(Message::ID("Graph_Cycle").is_err());

	assert!(Message::ID("-graph").is_err());
}
