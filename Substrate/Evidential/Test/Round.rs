//! Tests for `Evidential`.
//!
//! Every word round-trips through `Name`/`Parse`; records render one line with
//! cleaned fields; the message standard refuses the drift it names.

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
