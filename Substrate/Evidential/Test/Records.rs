//! # Evidential::Test::Round::Records: records render and clean their fields

/// `Text`, `Nested`, `Refused`, `Clean`, `Join` and `Error_Line` render one
/// cleaned line.
#[test]
fn Fn() {
	let Line = Text::Fn(Enum::Done, &["subject", "one\ttwo"]);

	assert_eq!(Line, "done\tsubject\tone two");

	assert!(!Line.contains('\t') || Line.matches('\t').count() == 2);

	assert_eq!(Nested::Fn(Enum::Note, &["detail"]), "\tnote\tdetail");

	assert_eq!(
		Refused::Fn("graph", Enum::Fail, "bad\nedge"),
		"warn\tgraph\tfail\tbad edge"
	);

	assert_eq!(Clean::Fn("a\tb\nc\rd"), "a b c d");

	assert_eq!(Join::Fn("kind", &["a", "b"]), "kind	a	b");

	assert_eq!(
		Error_Line::Fn("E42", "graph-cycle", "graph", "cycle in nodes"),
		"error	E42	graph-cycle	graph	cycle in nodes"
	);
}

use Evidential::Field::Clean;
use Evidential::Record::{Error_Line, Join, Nested, Refused, Text};
use Evidential::Record::Word::Enum::Enum;
